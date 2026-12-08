use super::{Call, Definition, Index};
use std::collections::BTreeSet;
use std::io;
use tree_sitter::{Node, Parser};

fn children(node: Node<'_>) -> impl Iterator<Item = Node<'_>> {
    (0..node.named_child_count()).filter_map(move |i| node.named_child(i as u32))
}

fn text<'a>(node: Node<'_>, source: &'a str) -> &'a str {
    &source[node.byte_range()]
}

fn path_parts(node: Node<'_>, source: &str) -> Vec<String> {
    text(node, source)
        .split("::")
        .map(str::trim)
        .map(str::to_owned)
        .collect()
}

fn imports(
    node: Node<'_>,
    source: &str,
    prefix: &[String],
    out: &mut Vec<(String, Vec<String>)>,
) -> bool {
    match node.kind() {
        "use_list" => children(node).fold(false, |unknown, item| {
            imports(item, source, prefix, out) || unknown
        }),
        "scoped_use_list" => {
            let (Some(path), Some(list)) = (
                node.child_by_field_name("path"),
                node.child_by_field_name("list"),
            ) else {
                return true;
            };
            let mut prefix = prefix.to_vec();
            prefix.extend(path_parts(path, source));
            imports(list, source, &prefix, out)
        }
        "use_as_clause" => {
            let (Some(path), Some(alias)) = (
                node.child_by_field_name("path"),
                node.child_by_field_name("alias"),
            ) else {
                return true;
            };
            let mut path_parts_full = prefix.to_vec();
            path_parts_full.extend(path_parts(path, source));
            out.push((text(alias, source).to_owned(), path_parts_full));
            false
        }
        "identifier" | "scoped_identifier" => {
            let mut path = prefix.to_vec();
            path.extend(path_parts(node, source));
            if let Some(alias) = path.last() {
                out.push((alias.to_owned(), path));
            }
            false
        }
        "line_comment" | "block_comment" => false,
        _ => true,
    }
}

fn collect_names(node: Node<'_>, source: &str, names: &mut BTreeSet<String>) {
    if matches!(node.kind(), "identifier" | "shorthand_field_identifier") {
        names.insert(text(node, source).to_owned());
    }
    for child in children(node) {
        collect_names(child, source, names);
    }
}

#[derive(Default)]
struct Body {
    names: BTreeSet<String>,
    uncertain: bool,
    calls: Vec<(String, tree_sitter::Point, bool)>,
}

impl Body {
    fn visit(&mut self, node: Node<'_>, source: &str) {
        match node.kind() {
            "function_item" | "mod_item" | "use_declaration" | "macro_definition" => {
                self.uncertain = true;
                return;
            }
            "parameter" | "let_declaration" | "let_condition" | "for_expression" | "match_arm" => {
                if let Some(pattern) = node.child_by_field_name("pattern") {
                    collect_names(pattern, source, &mut self.names);
                }
            }
            "closure_parameters" => collect_names(node, source, &mut self.names),
            "call_expression" => {
                if let Some(function) = node.child_by_field_name("function") {
                    let direct = function.kind() == "identifier";
                    self.calls.push((
                        text(function, source).to_owned(),
                        function.start_position(),
                        direct,
                    ));
                }
            }
            _ => {}
        }
        for child in children(node) {
            self.visit(child, source);
        }
    }
}

impl Index {
    pub(super) fn from_sources(sources: &[(&str, &str, &str)]) -> Result<Self, io::Error> {
        let mut index = Self::default();
        let mut parser = Parser::new();
        parser
            .set_language(&tree_sitter_rust::LANGUAGE.into())
            .map_err(io::Error::other)?;
        for &(module, path, source) in sources {
            let tree = parser
                .parse(source, None)
                .ok_or_else(|| io::Error::other("parser returned no tree"))?;
            if tree.root_node().has_error() {
                return Err(io::Error::other(format!("syntax errors in {path}")));
            }
            let mut configured = false;
            for item in children(tree.root_node()) {
                match item.kind() {
                    "attribute_item" => {
                        let attr = item.named_child(0).and_then(|attr| attr.named_child(0));
                        configured |= attr
                            .is_some_and(|name| matches!(text(name, source), "cfg" | "cfg_attr"));
                        continue;
                    }
                    "line_comment" | "block_comment" => continue,
                    _ => {}
                }
                let public = children(item).any(|node| {
                    node.kind() == "visibility_modifier" && text(node, source) == "pub"
                });
                match item.kind() {
                    "function_item" => {
                        if let (Some(name), Some(params), Some(body)) = (
                            item.child_by_field_name("name"),
                            item.child_by_field_name("parameters"),
                            item.child_by_field_name("body"),
                        ) {
                            let caller = text(name, source);
                            let key = format!("{module}::{caller}");
                            if configured {
                                index.ambiguous.insert(key);
                            } else {
                                let position = name.start_position();
                                let definition = Definition {
                                    path: path.into(),
                                    line: position.row + 1,
                                    column: position.column + 1,
                                    public,
                                };
                                if index.defs.insert(key.clone(), definition).is_some() {
                                    index.ambiguous.insert(key);
                                }
                                let mut scan = Body::default();
                                scan.visit(params, source);
                                scan.visit(body, source);
                                for (name, position, direct) in scan.calls {
                                    index.calls.push(Call {
                                        module: module.into(),
                                        caller: caller.into(),
                                        path: path.into(),
                                        line: position.row + 1,
                                        column: position.column + 1,
                                        direct: direct
                                            && !scan.uncertain
                                            && !scan.names.contains(&name),
                                        name,
                                    });
                                }
                            }
                        }
                    }
                    "use_declaration" => {
                        if let Some(argument) = item.child_by_field_name("argument") {
                            let mut bindings = Vec::new();
                            if imports(argument, source, &[], &mut bindings) {
                                index.glob_modules.insert(module.into());
                            }
                            for (alias, path) in bindings {
                                let key = format!("{module}::{alias}");
                                if configured || path.iter().any(String::is_empty) {
                                    index.ambiguous.insert(key);
                                } else {
                                    index.imports.entry(key).or_default().push((path, public));
                                }
                            }
                        }
                    }
                    "mod_item" => {
                        if let Some(name) = item.child_by_field_name("name") {
                            let key = format!("{module}::{}", text(name, source));
                            if configured {
                                index.ambiguous.insert(key);
                            } else {
                                index.local_modules.insert(key);
                            }
                        }
                    }
                    _ => {}
                }
                configured = false;
            }
        }
        Ok(index)
    }
}
