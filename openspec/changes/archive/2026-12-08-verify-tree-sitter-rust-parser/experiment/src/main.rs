mod syntax;

use std::collections::{BTreeMap, BTreeSet};
use std::{env, fs};

struct Definition {
    path: String,
    line: usize,
    column: usize,
    public: bool,
}

struct Call {
    module: String,
    caller: String,
    path: String,
    name: String,
    line: usize,
    column: usize,
    direct: bool,
}

#[derive(Default)]
struct Index {
    defs: BTreeMap<String, Definition>,
    imports: BTreeMap<String, Vec<(Vec<String>, bool)>>,
    ambiguous: BTreeSet<String>,
    glob_modules: BTreeSet<String>,
    local_modules: BTreeSet<String>,
    calls: Vec<Call>,
}

impl Index {
    fn target(&self, call: &Call) -> Option<String> {
        if !call.direct {
            return None;
        }
        let mut key = format!("{}::{}", call.module, call.name);
        let mut seen = BTreeSet::new();
        let mut external = false;
        while seen.insert(key.clone()) {
            let (module, _) = key.rsplit_once("::")?;
            if self.ambiguous.contains(&key) {
                return None;
            }
            match (self.defs.get(&key), self.imports.get(&key)) {
                (Some(def), None) if !external || def.public => return Some(key),
                (None, Some(bindings)) => {
                    let [(path, public)] = bindings.as_slice() else {
                        return None;
                    };
                    if external && !public {
                        return None;
                    }
                    let root = module.split("::").next()?;
                    let (first, rest) = path.split_first()?;
                    let rest = rest.join("::");
                    key = match first.as_str() {
                        "self" => format!("{module}::{rest}"),
                        "crate" => format!("{root}::{rest}"),
                        "super" => format!("{}::{rest}", module.rsplit_once("::")?.0),
                        _ if !rest.is_empty() && first != root => {
                            let binding = format!("{module}::{first}");
                            if self.glob_modules.contains(module)
                                || self.imports.contains_key(&binding)
                                || self.ambiguous.contains(&binding)
                            {
                                return None;
                            }
                            if self.local_modules.contains(&binding) {
                                format!("{binding}::{rest}")
                            } else {
                                external = true;
                                path.join("::")
                            }
                        }
                        _ => return None,
                    };
                }
                _ => return None,
            }
        }
        None
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let files: Vec<_> = env::args()
        .skip(1)
        .map(|arg| {
            let (module, path) = arg.split_once('=').ok_or("expected module=path")?;
            Ok::<_, Box<dyn std::error::Error>>((
                module.to_owned(),
                path.to_owned(),
                fs::read_to_string(path)?,
            ))
        })
        .collect::<Result<_, _>>()?;
    if files.is_empty() {
        return Err("at least one module=path is required".into());
    }
    let sources: Vec<_> = files
        .iter()
        .map(|(module, path, text)| (module.as_str(), path.as_str(), text.as_str()))
        .collect();
    let index = Index::from_sources(&sources)?;
    println!("symbol\tmodule\tcaller\tfile\tline\tcolumn\ttarget\tbasis");
    for (name, def) in &index.defs {
        if !index.ambiguous.contains(name) {
            println!(
                "{name}\t\t\t{}\t{}\t{}\t\tdefinition",
                def.path, def.line, def.column
            );
        }
    }
    for call in &index.calls {
        let target = index.target(call);
        let basis = match &target {
            Some(target) if target == &format!("{}::{}", call.module, call.name) => "same-module",
            Some(_) => "explicit-import",
            None => "unresolved",
        };
        println!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{basis}",
            call.name,
            call.module,
            call.caller,
            call.path,
            call.line,
            call.column,
            target.as_deref().unwrap_or("")
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_explicit_import_and_reports_positions() {
        let index = Index::from_sources(&[
            (
                "app",
                "main.rs",
                "use lib::renamed as imported;\nfn caller() { imported(); }",
            ),
            ("lib", "lib.rs", "pub use self::inner::actual as renamed;"),
            ("lib::inner", "inner.rs", "\npub fn actual() {}"),
        ])
        .unwrap();
        assert_eq!(index.defs["lib::inner::actual"].line, 2);
        let edge = &index.calls[0];
        assert_eq!((edge.line, edge.column), (2, 15));
        assert_eq!(index.target(edge).as_deref(), Some("lib::inner::actual"));
    }

    #[test]
    fn keeps_shadowed_and_same_named_calls_unresolved() {
        let index = Index::from_sources(&[
            ("app", "main.rs", "fn target() {}\nfn direct() { target(); }\nfn shadowed(target: fn()) { target(); }\nfn missing() { shared(); }"),
            ("lib", "lib.rs", "pub fn shared() {}"),
            ("other", "other.rs", "pub fn shared() {}"),
        ]).unwrap();
        assert_eq!(
            index.target(&index.calls[0]).as_deref(),
            Some("app::target")
        );
        assert_eq!(index.target(&index.calls[1]), None);
        assert_eq!(index.target(&index.calls[2]), None);
    }
}
