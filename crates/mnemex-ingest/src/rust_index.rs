//! Discover and parse the Rust modules reachable from local Cargo targets.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use mnemex_core::ids::{ContentHash, KoId};
use mnemex_core::lifecycle::UnixMillis;
use serde_json::Value;
use tree_sitter::{Node, Parser};

use crate::scan::{content_hash, first16, modified_millis, sha256};

mod calls;
pub use calls::RustCall;

/// A source range with zero-based byte offsets and one-based lines and columns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceRange {
    pub path: PathBuf,
    pub start_byte: usize,
    pub end_byte: usize,
    pub start_line: usize,
    pub start_column: usize,
    pub end_line: usize,
    pub end_column: usize,
}

impl SourceRange {
    fn new(path: &Path, node: Node<'_>) -> Self {
        let start = node.start_position();
        let end = node.end_position();
        Self {
            path: path.to_owned(),
            start_byte: node.start_byte(),
            end_byte: node.end_byte(),
            start_line: start.row + 1,
            start_column: start.column + 1,
            end_line: end.row + 1,
            end_column: end.column + 1,
        }
    }
}

/// A free-function definition under a Cargo target.
#[derive(Debug)]
pub struct RustSymbol {
    pub id: KoId,
    pub content_hash: ContentHash,
    pub created_at: UnixMillis,
    pub name: String,
    pub qualified_name: String,
    pub location: SourceRange,
}

/// The definitions found by a local Cargo scan.
#[derive(Debug, Default)]
pub struct RustIndex {
    pub symbols: Vec<RustSymbol>,
    pub calls: Vec<RustCall>,
}

struct Target {
    namespace: String,
    path: PathBuf,
    externs: BTreeMap<String, String>,
}

/// Discover Rust source files reachable from the root Cargo manifest.
pub fn scan_rust(root: &Path) -> io::Result<RustIndex> {
    let root = root.canonicalize()?;
    match fs::metadata(root.join("Cargo.toml")) {
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(RustIndex::default()),
        Err(error) => return Err(error),
    }

    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .map_err(io::Error::other)?;
    let mut scan = Scan {
        root: &root,
        parser,
        ancestors: BTreeSet::new(),
        index: RustIndex::default(),
        calls: calls::CallAnalysis::default(),
        crate_root: String::new(),
        conditional_modules: BTreeSet::new(),
        occurrences: BTreeMap::new(),
    };
    let mut externs = BTreeMap::new();
    for target in cargo_targets(&root)? {
        scan.crate_root.clone_from(&target.namespace);
        externs.insert(target.namespace.clone(), target.externs);
        scan.file(&target.path, &target.namespace, None)?;
    }
    scan.index.calls = scan.calls.finish(&scan.index.symbols, &externs);
    Ok(scan.index)
}

fn cargo_targets(root: &Path) -> io::Result<Vec<Target>> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let output = Command::new(cargo)
        .current_dir(root)
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
        ])
        .output()?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "Cargo metadata failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    let metadata: Value = serde_json::from_slice(&output.stdout).map_err(io::Error::other)?;
    metadata_targets(&metadata)
}

fn metadata_targets(metadata: &Value) -> io::Result<Vec<Target>> {
    let members = array(&metadata["workspace_members"], "workspace_members")?;
    let packages = array(&metadata["packages"], "packages")?;
    let libraries: BTreeMap<_, _> = packages
        .iter()
        .filter(|package| members.contains(&package["id"]))
        .filter_map(|package| {
            let directory = Path::new(package["manifest_path"].as_str()?).parent()?;
            let library = package["targets"].as_array()?.iter().find(|target| {
                target["kind"].as_array().is_some_and(|kinds| {
                    kinds.iter().any(|kind| {
                        matches!(kind.as_str(), Some("lib" | "rlib" | "dylib" | "proc-macro"))
                    })
                })
            })?;
            Some((directory, library["name"].as_str()?.replace('-', "_")))
        })
        .collect();
    let mut targets = Vec::new();
    for package in packages {
        if !members.contains(&package["id"]) {
            continue;
        }
        let package_name = string(&package["name"], "package.name")?.replace('-', "_");
        let mut externs = BTreeMap::new();
        for dependency in package["dependencies"].as_array().into_iter().flatten() {
            if !dependency["target"].is_null()
                || !dependency["kind"].is_null()
                || dependency["optional"].as_bool() == Some(true)
            {
                continue;
            }
            let Some(path) = dependency["path"].as_str() else {
                continue;
            };
            if let Some(library) = libraries.get(Path::new(path)) {
                let alias = dependency["rename"]
                    .as_str()
                    .map_or_else(|| library.clone(), |rename| rename.replace('-', "_"));
                externs.insert(alias, library.clone());
            }
        }
        if let Some(library) = package["manifest_path"]
            .as_str()
            .and_then(|path| Path::new(path).parent())
            .and_then(|path| libraries.get(path))
        {
            externs.insert(library.clone(), library.clone());
        }
        for target in array(&package["targets"], "package.targets")? {
            let path = PathBuf::from(string(&target["src_path"], "target.src_path")?);
            if path.extension().and_then(|ext| ext.to_str()) != Some("rs") {
                continue;
            }
            let name = string(&target["name"], "target.name")?.replace('-', "_");
            let kinds = array(&target["kind"], "target.kind")?;
            let kind = match kinds.first() {
                Some(kind) => string(kind, "target.kind[0]")?,
                None => return Err(io::Error::other("Cargo target has no kind")),
            };
            let namespace = match kind {
                "bin" | "test" | "example" | "bench" | "custom-build" => {
                    format!("{package_name}::{kind}::{name}")
                }
                _ => name,
            };
            targets.push(Target {
                namespace,
                path,
                externs: externs.clone(),
            });
        }
    }
    Ok(targets)
}

fn array<'a>(value: &'a Value, field: &str) -> io::Result<&'a [Value]> {
    value
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| io::Error::other(format!("expected Cargo array: {field}")))
}

fn string<'a>(value: &'a Value, field: &str) -> io::Result<&'a str> {
    value
        .as_str()
        .ok_or_else(|| io::Error::other(format!("expected Cargo string: {field}")))
}

struct Scan<'a> {
    root: &'a Path,
    parser: Parser,
    ancestors: BTreeSet<PathBuf>,
    index: RustIndex,
    calls: calls::CallAnalysis,
    crate_root: String,
    conditional_modules: BTreeSet<String>,
    occurrences: BTreeMap<(PathBuf, String), usize>,
}

impl Scan<'_> {
    fn file(
        &mut self,
        path: &Path,
        namespace: &str,
        module_dir: Option<PathBuf>,
    ) -> io::Result<()> {
        let path = match path.canonicalize() {
            Ok(path) => path,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
        };
        let Ok(relative) = path.strip_prefix(self.root) else {
            return Ok(());
        };
        if !self.ancestors.insert(path.clone()) {
            return Ok(());
        }
        let directory = path
            .parent()
            .ok_or_else(|| io::Error::other("Rust source has no parent"))?;
        let module_dir = module_dir.unwrap_or_else(|| directory.to_owned());
        let source = fs::read_to_string(&path)?;
        let tree = self
            .parser
            .parse(&source, None)
            .ok_or_else(|| io::Error::other("Rust parsing did not complete"))?;
        let result = self.items(
            tree.root_node(),
            &source,
            relative,
            namespace,
            &module_dir,
            directory,
        );
        self.ancestors.remove(&path);
        result
    }

    fn items(
        &mut self,
        body: Node<'_>,
        source: &str,
        relative: &Path,
        namespace: &str,
        module_dir: &Path,
        path_dir: &Path,
    ) -> io::Result<()> {
        let mut attributes = Vec::new();
        let module_conditional = self.conditional_modules.contains(namespace);
        let mut cursor = body.walk();
        for item in body.named_children(&mut cursor) {
            match item.kind() {
                "attribute_item" => {
                    attributes.push(item);
                    continue;
                }
                "line_comment" | "block_comment" => continue,
                "use_declaration" if !item.has_error() => {
                    self.calls.add_import(
                        namespace,
                        item,
                        source,
                        module_conditional || calls::conditional(&attributes, source),
                    );
                }
                "const_item" | "static_item" | "struct_item" | "enum_item" | "trait_item"
                | "type_item" | "union_item" => self.calls.add_other(namespace, item, source),
                "function_item" if !item.has_error() => {
                    if let Some(name) = item.child_by_field_name("name") {
                        let name = &source[name.byte_range()];
                        let qualified_name = format!("{namespace}::{name}");
                        let occurrence = self
                            .occurrences
                            .entry((relative.to_owned(), qualified_name.clone()))
                            .or_default();
                        let mut material = b"mnemex:rust-symbol\0".to_vec();
                        for field in [
                            self.root.as_os_str().as_encoded_bytes(),
                            relative.as_os_str().as_encoded_bytes(),
                            qualified_name.as_bytes(),
                        ] {
                            material.extend_from_slice(field);
                            material.push(0);
                        }
                        material.extend_from_slice(&occurrence.to_be_bytes());
                        *occurrence += 1;
                        let symbol = RustSymbol {
                            id: KoId::new(first16(&sha256(&material))),
                            content_hash: content_hash(
                                relative,
                                source[item.byte_range()].as_bytes(),
                            )
                            .map_err(io::Error::other)?,
                            created_at: modified_millis(&self.root.join(relative))
                                .map_err(io::Error::other)?,
                            name: name.to_owned(),
                            qualified_name,
                            location: SourceRange::new(relative, item),
                        };
                        self.calls.function(
                            &symbol,
                            item,
                            source,
                            namespace,
                            &self.crate_root,
                            module_conditional || calls::conditional(&attributes, source),
                        );
                        self.index.symbols.push(symbol);
                    }
                }
                "mod_item" if !item.has_error() => {
                    if let Some(name) = item.child_by_field_name("name") {
                        let name = &source[name.byte_range()];
                        let child_namespace = format!("{namespace}::{name}");
                        if module_conditional || calls::conditional(&attributes, source) {
                            self.conditional_modules.insert(child_namespace.clone());
                        }
                        let child_dir = module_dir.join(name);
                        if let Some(inline) = item.child_by_field_name("body") {
                            self.items(
                                inline,
                                source,
                                relative,
                                &child_namespace,
                                &child_dir,
                                &child_dir,
                            )?;
                        } else if let Some(path) = module_path(&attributes, source) {
                            let child = path_dir.join(path);
                            self.file(
                                &child,
                                &child_namespace,
                                child.parent().map(Path::to_owned),
                            )?;
                        } else {
                            let flat = module_dir.join(format!("{name}.rs"));
                            let nested = child_dir.join("mod.rs");
                            match (flat.is_file(), nested.is_file()) {
                                (true, false) => {
                                    self.file(&flat, &child_namespace, Some(child_dir))?
                                }
                                (false, true) => {
                                    self.file(&nested, &child_namespace, Some(child_dir))?
                                }
                                _ => {}
                            }
                        }
                    }
                }
                _ => {}
            }
            attributes.clear();
        }
        Ok(())
    }
}

fn module_path(attributes: &[Node<'_>], source: &str) -> Option<String> {
    attributes.iter().find_map(|attribute| {
        let text = source[attribute.byte_range()]
            .strip_prefix("#[")?
            .strip_suffix(']')?;
        let (name, value) = text.split_once('=')?;
        if name.trim() != "path" {
            return None;
        }
        let value = value.trim();
        if let Ok(path) = serde_json::from_str(value) {
            return Some(path);
        }
        let raw = value.strip_prefix('r')?;
        let opening = raw.find('"')?;
        let hashes = &raw[..opening];
        if !hashes.bytes().all(|byte| byte == b'#') {
            return None;
        }
        raw[opening + 1..]
            .strip_suffix(hashes)?
            .strip_suffix('"')
            .map(str::to_owned)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_targets_with_the_same_crate_name() {
        let data = serde_json::json!({
            "workspace_members": ["sample"],
            "packages": [{"id": "sample", "name": "sample", "targets": [
                {"name": "sample", "kind": ["lib"], "src_path": "/sample/src/lib.rs"},
                {"name": "sample", "kind": ["bin"], "src_path": "/sample/src/main.rs"}
            ]}]
        });
        let targets = metadata_targets(&data).unwrap();
        assert_eq!(targets[0].namespace, "sample");
        assert_eq!(targets[1].namespace, "sample::bin::sample");
    }
}
