use std::collections::{BTreeMap, BTreeSet};
use std::{env, fs};
use syn::visit::{self, Visit};
use syn::{Item, UseTree};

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

fn imports(tree: &UseTree, prefix: Vec<String>, out: &mut Vec<(String, Vec<String>)>) -> bool {
    match tree {
        UseTree::Path(path) => {
            let mut prefix = prefix;
            prefix.push(path.ident.to_string());
            imports(&path.tree, prefix, out)
        }
        UseTree::Group(group) => group.items.iter().fold(false, |glob, item| {
            imports(item, prefix.clone(), out) || glob
        }),
        UseTree::Name(name) => {
            let name = name.ident.to_string();
            let mut prefix = prefix;
            prefix.push(name.clone());
            out.push((name, prefix));
            false
        }
        UseTree::Rename(rename) => {
            let mut prefix = prefix;
            prefix.push(rename.ident.to_string());
            out.push((rename.rename.to_string(), prefix));
            false
        }
        UseTree::Glob(_) => true,
    }
}

#[derive(Default)]
struct Body {
    bound: BTreeSet<String>,
    uncertain: bool,
    calls: Vec<(String, proc_macro2::LineColumn, bool)>,
}

impl<'ast> Visit<'ast> for Body {
    fn visit_pat_ident(&mut self, pattern: &'ast syn::PatIdent) {
        self.bound.insert(pattern.ident.to_string());
        visit::visit_pat_ident(self, pattern);
    }

    fn visit_item(&mut self, _: &'ast Item) {
        self.uncertain = true;
    }

    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        use syn::spanned::Spanned;
        let (name, direct) = match call.func.as_ref() {
            syn::Expr::Path(path) if path.qself.is_none() && path.path.segments.len() == 1 => (
                path.path.segments[0].ident.to_string(),
                path.path.leading_colon.is_none(),
            ),
            _ => ("<indirect-or-qualified>".into(), false),
        };
        self.calls.push((name, call.func.span().start(), direct));
        visit::visit_expr_call(self, call);
    }

    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        self.calls
            .push((call.method.to_string(), call.method.span().start(), false));
        visit::visit_expr_method_call(self, call);
    }
}

fn configuration_dependent(attrs: &[syn::Attribute]) -> bool {
    attrs
        .iter()
        .any(|attr| attr.path().is_ident("cfg") || attr.path().is_ident("cfg_attr"))
}

impl Index {
    fn from_sources(sources: &[(&str, &str, &str)]) -> Result<Self, syn::Error> {
        let mut index = Self::default();
        for &(module, path, source) in sources {
            for item in syn::parse_file(source)?.items {
                match item {
                    Item::Fn(fun) => {
                        let key = format!("{module}::{}", fun.sig.ident);
                        if configuration_dependent(&fun.attrs) {
                            index.ambiguous.insert(key);
                            continue;
                        }
                        let position = fun.sig.ident.span().start();
                        let definition = Definition {
                            path: path.into(),
                            line: position.line,
                            column: position.column + 1,
                            public: matches!(fun.vis, syn::Visibility::Public(_)),
                        };
                        if index.defs.insert(key.clone(), definition).is_some() {
                            index.ambiguous.insert(key);
                        }
                        let mut body = Body::default();
                        body.visit_signature(&fun.sig);
                        body.visit_block(&fun.block);
                        for (name, position, direct) in body.calls {
                            index.calls.push(Call {
                                module: module.into(),
                                caller: fun.sig.ident.to_string(),
                                path: path.into(),
                                line: position.line,
                                column: position.column + 1,
                                direct: direct && !body.uncertain && !body.bound.contains(&name),
                                name,
                            });
                        }
                    }
                    Item::Use(item) => {
                        let mut bindings = Vec::new();
                        if imports(&item.tree, Vec::new(), &mut bindings) {
                            index.glob_modules.insert(module.into());
                        }
                        for (alias, path) in bindings {
                            let key = format!("{module}::{alias}");
                            if configuration_dependent(&item.attrs) || item.leading_colon.is_some()
                            {
                                index.ambiguous.insert(key);
                            } else {
                                index
                                    .imports
                                    .entry(key)
                                    .or_default()
                                    .push((path, matches!(item.vis, syn::Visibility::Public(_))));
                            }
                        }
                    }
                    Item::Mod(item) => {
                        let key = format!("{module}::{}", item.ident);
                        if configuration_dependent(&item.attrs) {
                            index.ambiguous.insert(key);
                        } else {
                            index.local_modules.insert(key);
                        }
                    }
                    _ => {}
                }
            }
        }
        Ok(index)
    }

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
