use std::collections::{BTreeMap, BTreeSet};

use mnemex_core::ids::KoId;
use tree_sitter::Node;

use super::{RustSymbol, SourceRange};

#[derive(Debug)]
pub struct RustCall {
    pub caller: String,
    pub caller_id: KoId,
    pub target: Option<String>,
    pub expression: String,
    pub location: SourceRange,
    pub basis: String,
}

struct Import {
    name: String,
    path: Vec<String>,
    conditional: bool,
}

#[derive(Default)]
pub(super) struct CallAnalysis {
    imports: BTreeMap<String, Vec<Import>>,
    conditional: BTreeSet<String>,
    other_names: BTreeSet<String>,
    calls: Vec<PendingCall>,
}

struct PendingCall {
    evidence: RustCall,
    module: String,
    crate_root: String,
    path: Vec<String>,
    shadowed: bool,
}

pub(super) fn conditional(attributes: &[Node<'_>], source: &str) -> bool {
    attributes.iter().any(|item| {
        let text = source[item.byte_range()]
            .trim_start_matches("#[")
            .trim_start();
        text.starts_with("cfg(")
            || text.starts_with("cfg_attr(")
            || text.starts_with("cfg (")
            || text.starts_with("cfg_attr (")
    })
}

impl CallAnalysis {
    pub(super) fn add_other(&mut self, module: &str, item: Node<'_>, source: &str) {
        if let Some(name) = item.child_by_field_name("name") {
            self.other_names
                .insert(format!("{module}::{}", &source[name.byte_range()]));
        }
    }

    pub(super) fn add_import(
        &mut self,
        module: &str,
        item: Node<'_>,
        source: &str,
        conditional: bool,
    ) {
        if let Some(argument) = item.child_by_field_name("argument") {
            flatten_import(
                argument,
                source,
                &[],
                conditional,
                self.imports.entry(module.to_owned()).or_default(),
            );
        }
    }

    pub(super) fn function(
        &mut self,
        symbol: &RustSymbol,
        item: Node<'_>,
        source: &str,
        module: &str,
        crate_root: &str,
        conditional: bool,
    ) {
        if conditional {
            self.conditional.insert(symbol.qualified_name.clone());
        }
        let mut scope = BTreeSet::new();
        if let Some(parameters) = item.child_by_field_name("parameters") {
            let mut cursor = parameters.walk();
            for parameter in parameters.named_children(&mut cursor) {
                if let Some(pattern) = parameter.child_by_field_name("pattern") {
                    bindings(pattern, source, &mut scope);
                }
            }
        }
        if let Some(body) = item.child_by_field_name("body") {
            let mut visitor = Visitor {
                symbol,
                source,
                module,
                crate_root,
                calls: &mut self.calls,
            };
            visitor.walk(body, &scope, conditional);
        }
    }

    pub(super) fn finish(
        self,
        symbols: &[RustSymbol],
        externs: &BTreeMap<String, BTreeMap<String, String>>,
    ) -> Vec<RustCall> {
        let mut counts = BTreeMap::new();
        for symbol in symbols {
            *counts
                .entry(symbol.qualified_name.as_str())
                .or_insert(0usize) += 1;
        }
        let resolver = Resolver {
            imports: &self.imports,
            conditional: &self.conditional,
            other_names: &self.other_names,
            counts,
            externs,
        };
        self.calls
            .into_iter()
            .map(|mut call| {
                let mut imports = BTreeSet::new();
                if !call.shadowed {
                    if let Some(target) =
                        resolver.path(&call.path, &call.module, &call.crate_root, &mut imports)
                    {
                        call.evidence.target = Some(target);
                        call.evidence.basis = if imports.is_empty() {
                            format!("{} in {}", call.path.join("::"), call.module)
                        } else {
                            let imports = imports
                                .into_iter()
                                .map(|(module, name)| format!("{module}::{name}"))
                                .collect::<Vec<_>>();
                            format!("explicit import {}", imports.join(", "))
                        };
                    }
                }
                call.evidence
            })
            .collect()
    }
}

struct Visitor<'a> {
    symbol: &'a RustSymbol,
    source: &'a str,
    module: &'a str,
    crate_root: &'a str,
    calls: &'a mut Vec<PendingCall>,
}

impl Visitor<'_> {
    fn walk(&mut self, node: Node<'_>, scope: &BTreeSet<String>, uncertain: bool) {
        match node.kind() {
            "function_item" | "macro_invocation" | "macro_definition" => return,
            "if_expression" | "while_expression" => {
                if let Some(condition) = node.child_by_field_name("condition") {
                    self.conditional_body(node, condition, scope, uncertain);
                    return;
                }
            }
            "block" => {
                self.block(node, scope.clone(), uncertain);
                return;
            }
            "call_expression" => {
                if let Some(function) = node.child_by_field_name("function") {
                    let function = if function.kind() == "generic_function" {
                        function.child_by_field_name("function").unwrap_or(function)
                    } else {
                        function
                    };
                    if let Some(parts) = path_parts(function, self.source) {
                        let shadowed =
                            uncertain || parts.first().is_some_and(|name| scope.contains(name));
                        self.calls.push(PendingCall {
                            evidence: RustCall {
                                caller: self.symbol.qualified_name.clone(),
                                caller_id: self.symbol.id,
                                target: None,
                                expression: self.source[node.byte_range()].to_owned(),
                                location: SourceRange::new(&self.symbol.location.path, node),
                                basis: if shadowed {
                                    "conditional or shadowed"
                                } else {
                                    "no proven target"
                                }
                                .to_owned(),
                            },
                            module: self.module.to_owned(),
                            crate_root: self.crate_root.to_owned(),
                            path: parts,
                            shadowed,
                        });
                    }
                }
            }
            _ => {}
        }
        let binding = match node.kind() {
            "closure_expression" => node.child_by_field_name("parameters"),
            "for_expression" | "match_arm" => node.child_by_field_name("pattern"),
            _ => None,
        };
        let scoped_bindings = binding.map(|pattern| {
            let mut scoped = scope.clone();
            bindings(pattern, self.source, &mut scoped);
            scoped
        });
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            if binding != Some(child) {
                self.walk(child, scoped_bindings.as_ref().unwrap_or(scope), uncertain);
            }
        }
    }

    fn conditional_body(
        &mut self,
        node: Node<'_>,
        condition: Node<'_>,
        scope: &BTreeSet<String>,
        uncertain: bool,
    ) {
        let mut consequence = scope.clone();
        self.condition(condition, &mut consequence, uncertain);
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            if child != condition {
                let scoped = if child.kind() == "else_clause" {
                    scope
                } else {
                    &consequence
                };
                self.walk(child, scoped, uncertain);
            }
        }
    }

    fn condition(&mut self, node: Node<'_>, scope: &mut BTreeSet<String>, uncertain: bool) {
        match node.kind() {
            "let_condition" => {
                if let Some(value) = node.child_by_field_name("value") {
                    self.walk(value, scope, uncertain);
                }
                if let Some(pattern) = node.child_by_field_name("pattern") {
                    bindings(pattern, self.source, scope);
                }
            }
            "let_chain" => {
                let mut cursor = node.walk();
                for child in node.named_children(&mut cursor) {
                    self.condition(child, scope, uncertain);
                }
            }
            _ => self.walk(node, scope, uncertain),
        }
    }

    fn block(&mut self, node: Node<'_>, mut scope: BTreeSet<String>, uncertain: bool) {
        let mut cursor = node.walk();
        let statements: Vec<_> = node.named_children(&mut cursor).collect();
        let mut has_glob = false;
        for statement in &statements {
            match statement.kind() {
                "function_item" | "const_item" | "static_item" | "mod_item" | "struct_item"
                | "enum_item" | "trait_item" | "type_item" | "union_item" => {
                    if let Some(name) = statement.child_by_field_name("name") {
                        scope.insert(self.source[name.byte_range()].to_owned());
                    }
                }
                "use_declaration" => {
                    if let Some(argument) = statement.child_by_field_name("argument") {
                        let mut imports = Vec::new();
                        flatten_import(argument, self.source, &[], false, &mut imports);
                        for import in imports {
                            if import.name == "*" {
                                has_glob = true;
                            } else {
                                scope.insert(import.name);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        let mut attributes = Vec::new();
        for statement in statements {
            match statement.kind() {
                "attribute_item" => {
                    attributes.push(statement);
                    continue;
                }
                "line_comment" | "block_comment" => continue,
                _ => {}
            }
            self.walk(
                statement,
                &scope,
                uncertain || has_glob || conditional(&attributes, self.source),
            );
            if statement.kind() == "let_declaration" {
                if let Some(pattern) = statement.child_by_field_name("pattern") {
                    bindings(pattern, self.source, &mut scope);
                }
            }
            attributes.clear();
        }
    }
}

fn bindings(node: Node<'_>, source: &str, scope: &mut BTreeSet<String>) {
    if matches!(node.kind(), "identifier" | "shorthand_field_identifier") {
        scope.insert(source[node.byte_range()].to_owned());
        return;
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        bindings(child, source, scope);
    }
}

fn path_parts(node: Node<'_>, source: &str) -> Option<Vec<String>> {
    match node.kind() {
        "identifier" | "crate" | "self" | "super" => {
            Some(vec![source[node.byte_range()].to_owned()])
        }
        "scoped_identifier" => {
            let mut parts = match node.child_by_field_name("path") {
                Some(path) => path_parts(path, source)?,
                None => vec![String::new()],
            };
            parts.push(source[node.child_by_field_name("name")?.byte_range()].to_owned());
            Some(parts)
        }
        _ => None,
    }
}

fn flatten_import(
    node: Node<'_>,
    source: &str,
    prefix: &[String],
    conditional: bool,
    output: &mut Vec<Import>,
) {
    match node.kind() {
        "scoped_use_list" => {
            if let (Some(path), Some(list)) = (
                node.child_by_field_name("path"),
                node.child_by_field_name("list"),
            ) {
                if let Some(path) = path_parts(path, source) {
                    let mut qualified = prefix.to_vec();
                    qualified.extend(path);
                    flatten_import(list, source, &qualified, conditional, output);
                }
            }
        }
        "use_list" => {
            let mut cursor = node.walk();
            for child in node.named_children(&mut cursor) {
                flatten_import(child, source, prefix, conditional, output);
            }
        }
        "use_wildcard" => output.push(Import {
            name: "*".into(),
            path: Vec::new(),
            conditional,
        }),
        "use_as_clause" => {
            if let (Some(path), Some(alias)) = (
                node.child_by_field_name("path"),
                node.child_by_field_name("alias"),
            ) {
                if let Some(parts) = path_parts(path, source) {
                    let mut qualified = prefix.to_vec();
                    qualified.extend(parts);
                    if qualified.len() > 1 && qualified.last().is_some_and(|item| item == "self") {
                        qualified.pop();
                    }
                    output.push(Import {
                        name: source[alias.byte_range()].to_owned(),
                        path: qualified,
                        conditional,
                    });
                }
            }
        }
        _ => {
            if let Some(parts) = path_parts(node, source) {
                let mut qualified = prefix.to_vec();
                qualified.extend(parts);
                if qualified.len() > 1 && qualified.last().is_some_and(|item| item == "self") {
                    qualified.pop();
                }
                if let Some(name) = qualified.last().cloned() {
                    output.push(Import {
                        name,
                        path: qualified,
                        conditional,
                    });
                }
            }
        }
    }
}

struct Resolver<'a> {
    imports: &'a BTreeMap<String, Vec<Import>>,
    conditional: &'a BTreeSet<String>,
    other_names: &'a BTreeSet<String>,
    counts: BTreeMap<&'a str, usize>,
    externs: &'a BTreeMap<String, BTreeMap<String, String>>,
}

impl Resolver<'_> {
    fn path(
        &self,
        path: &[String],
        module: &str,
        root: &str,
        visited: &mut BTreeSet<(String, String)>,
    ) -> Option<String> {
        let (head, tail) = path.split_first()?;
        match head.as_str() {
            "crate" => self.local(tail, root, root, visited),
            "self" => self.local(tail, module, root, visited),
            "super" if module != root => {
                let (parent, _) = module.rsplit_once("::")?;
                if tail.first().is_some_and(|segment| segment == "super") {
                    self.path(tail, parent, root, visited)
                } else {
                    self.local(tail, parent, root, visited)
                }
            }
            "super" => None,
            "" => {
                let (dependency, remainder) = tail.split_first()?;
                let dependency_root = self.externs.get(root)?.get(dependency)?;
                self.local(remainder, dependency_root, dependency_root, visited)
            }
            _ => {
                if self.has_local(module, head) {
                    return self.local(path, module, root, visited);
                }
                let dependency_root = self.externs.get(root)?.get(head)?;
                self.local(tail, dependency_root, dependency_root, visited)
            }
        }
    }

    fn has_local(&self, module: &str, head: &str) -> bool {
        let qualified = format!("{module}::{head}");
        let descendant = format!("{qualified}::");
        self.counts.contains_key(qualified.as_str())
            || self.other_names.contains(&qualified)
            || self.imports.contains_key(&qualified)
            || self.counts.keys().any(|key| key.starts_with(&descendant))
            || self
                .imports
                .get(module)
                .is_some_and(|imports| imports.iter().any(|import| import.name == head))
    }

    fn local(
        &self,
        path: &[String],
        module: &str,
        root: &str,
        visited: &mut BTreeSet<(String, String)>,
    ) -> Option<String> {
        let (head, tail) = path.split_first()?;
        let qualified = format!("{module}::{head}");
        if self.conditional.contains(&qualified) || self.other_names.contains(&qualified) {
            return None;
        }
        let imports = self.imports.get(module).map_or(&[][..], Vec::as_slice);
        let mut named = imports.iter().filter(|import| import.name == *head);
        if let Some(import) = named.next() {
            if import.conditional
                || named.next().is_some()
                || self.counts.contains_key(qualified.as_str())
            {
                return None;
            }
            if !visited.insert((module.to_owned(), head.clone())) {
                return None;
            }
            let mut full = import.path.clone();
            full.extend_from_slice(tail);
            return self.path(&full, module, root, visited);
        }
        if tail.is_empty() {
            return (self.counts.get(qualified.as_str()) == Some(&1)).then_some(qualified);
        }
        self.local(tail, &qualified, root, visited)
    }
}
