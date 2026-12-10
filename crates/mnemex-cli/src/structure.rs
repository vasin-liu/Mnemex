use std::collections::BTreeMap;
use std::error::Error;
use std::io;
use std::path::{Path, PathBuf};

use mnemex_core::ids::SourceRefs;
use mnemex_core::ko::{CodeSymbol, KoCore, SymbolKind};
use mnemex_core::lifecycle::Lifecycle;
use mnemex_ingest::rust_index::{SourceRange, scan_rust};
use mnemex_store::rust_structure::{CodeRange, StructureCall, StructureDefinition};
use mnemex_store::sqlite::{SqliteStore, StoreError};

pub(super) struct Plan {
    repository: String,
    definitions: Vec<StructureDefinition>,
    calls: Vec<StructureCall>,
}

impl Plan {
    pub(super) fn scan(dir: &Path) -> Result<Self, Box<dyn Error>> {
        let repository = repository(dir)?;
        let index = scan_rust(dir)?;
        let ids: BTreeMap<_, _> = index
            .symbols
            .iter()
            .map(|symbol| (symbol.qualified_name.as_str(), symbol.id))
            .collect();
        let calls = index
            .calls
            .into_iter()
            .map(|call| -> io::Result<_> {
                Ok(StructureCall {
                    caller: call.caller_id,
                    target: call
                        .target
                        .as_deref()
                        .and_then(|name| ids.get(name).copied()),
                    range: code_range(call.location)?,
                    expression: call.expression,
                    basis: call.basis,
                })
            })
            .collect::<io::Result<_>>()?;
        let definitions = index
            .symbols
            .into_iter()
            .map(|symbol| -> io::Result<_> {
                Ok(StructureDefinition {
                    object: CodeSymbol {
                        core: KoCore {
                            id: symbol.id,
                            refs: SourceRefs {
                                path: Some(symbol.location.path.clone()),
                                content_hash: Some(symbol.content_hash),
                                commit: None,
                            },
                            lifecycle: Lifecycle::default(),
                            created_at: symbol.created_at,
                        },
                        name: symbol.name,
                        symbol_kind: SymbolKind::Function,
                        container: symbol
                            .qualified_name
                            .rsplit_once("::")
                            .map(|(module, _)| module.to_owned()),
                    },
                    qualified_name: symbol.qualified_name,
                    range: code_range(symbol.location)?,
                })
            })
            .collect::<io::Result<_>>()?;
        Ok(Self {
            repository,
            definitions,
            calls,
        })
    }

    pub(super) fn write(self, store: &SqliteStore) -> Result<(), StoreError> {
        store.replace_structure(&self.repository, &self.definitions, &self.calls)
    }
}

fn repository(dir: &Path) -> io::Result<String> {
    let path = dir.canonicalize()?;
    if !path.is_dir() {
        return Err(io::Error::other(
            "structure requires a repository directory",
        ));
    }
    path.into_os_string()
        .into_string()
        .map_err(|_| io::Error::other("repository path is not Unicode"))
}

fn code_range(range: SourceRange) -> io::Result<CodeRange> {
    let path = range
        .path
        .iter()
        .map(|part| {
            part.to_str()
                .ok_or_else(|| io::Error::other("Rust source path is not Unicode"))
        })
        .collect::<io::Result<Vec<_>>>()?
        .join("/");
    Ok(CodeRange {
        path,
        start_byte: i64::try_from(range.start_byte).map_err(io::Error::other)?,
        end_byte: i64::try_from(range.end_byte).map_err(io::Error::other)?,
        start_line: i64::try_from(range.start_line).map_err(io::Error::other)?,
        start_column: i64::try_from(range.start_column).map_err(io::Error::other)?,
        end_line: i64::try_from(range.end_line).map_err(io::Error::other)?,
        end_column: i64::try_from(range.end_column).map_err(io::Error::other)?,
    })
}

enum Query {
    Symbol(String),
    Caller(String),
}

pub(super) fn run(args: &[String]) -> Result<(), Box<dyn Error>> {
    let mut dir = None;
    let mut db = None;
    let mut query = None;
    let mut args = args.iter();
    while let Some(key) = args.next() {
        let value = args
            .next()
            .ok_or_else(|| format!("{key} requires a value"))?;
        match key.as_str() {
            "--dir" if dir.is_none() => dir = Some(PathBuf::from(value)),
            "--db" if db.is_none() => db = Some(PathBuf::from(value)),
            "--symbol" if query.is_none() => query = Some(Query::Symbol(value.clone())),
            "--caller" if query.is_none() => query = Some(Query::Caller(value.clone())),
            _ => return Err(format!("unknown or repeated structure argument: {key}").into()),
        }
    }
    let root = repository(&dir.ok_or("structure requires --dir")?)?;
    let store = SqliteStore::open_read_only(&db.ok_or("structure requires --db")?)?;
    match query.ok_or("structure requires --symbol or --caller")? {
        Query::Symbol(name) => {
            let rows = store.structure_definitions(&root, &name)?;
            println!(
                "symbol\tqualified\tpath\tstart_byte\tend_byte\tline\tcolumn\tend_line\tend_column"
            );
            for item in rows {
                let mut fields = vec![item.name, item.qualified_name];
                fields.extend(range_values(Some(&item.range)));
                print_row(fields);
            }
        }
        Query::Caller(name) => {
            let rows = store.structure_calls(&root, &name)?;
            println!(
                "caller\tcallee\ttarget\tpath\tstart_byte\tend_byte\tline\tcolumn\tend_line\tend_column\ttarget_path\ttarget_start_byte\ttarget_end_byte\ttarget_line\ttarget_column\ttarget_end_line\ttarget_end_column\texpression\tbasis"
            );
            for item in rows {
                let mut fields = match item.target.as_ref() {
                    Some(target) => vec![
                        item.caller,
                        target.name.clone(),
                        target.qualified_name.clone(),
                    ],
                    None => vec![item.caller, String::new(), String::new()],
                };
                fields.extend(range_values(Some(&item.range)));
                fields.extend(range_values(
                    item.target.as_ref().map(|target| &target.range),
                ));
                fields.extend([item.expression, item.basis]);
                print_row(fields);
            }
        }
    }
    Ok(())
}

fn range_values(range: Option<&CodeRange>) -> [String; 7] {
    range.map_or_else(Default::default, |range| {
        [
            range.path.clone(),
            range.start_byte.to_string(),
            range.end_byte.to_string(),
            range.start_line.to_string(),
            range.start_column.to_string(),
            range.end_line.to_string(),
            range.end_column.to_string(),
        ]
    })
}

fn print_row(fields: Vec<String>) {
    let escaped = fields
        .into_iter()
        .map(|field| {
            field
                .replace('\\', "\\\\")
                .replace('\t', "\\t")
                .replace('\r', "\\r")
                .replace('\n', "\\n")
        })
        .collect::<Vec<_>>();
    println!("{}", escaped.join("\t"));
}
