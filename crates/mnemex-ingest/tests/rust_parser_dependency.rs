#[test]
fn loads_rust_grammar_and_locates_function_name() {
    let language = tree_sitter_rust::LANGUAGE.into();
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&language).expect("load Rust grammar");
    assert_eq!(language.abi_version(), 15);

    let source = "// Synthetic fixture\nfn sample() {}\n";
    let tree = parser.parse(source, None).expect("parse Rust source");
    let root = tree.root_node();
    assert!(!root.has_error());
    let function = root.named_child(1).expect("find function definition");
    assert_eq!(function.kind(), "function_item");
    let name = function
        .child_by_field_name("name")
        .expect("find function name");
    assert_eq!(&source[name.byte_range()], "sample");
    assert_eq!(name.start_position(), tree_sitter::Point::new(1, 3));
    assert_eq!(name.end_position(), tree_sitter::Point::new(1, 9));
}
