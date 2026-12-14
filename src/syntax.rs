use tree_sitter::{Node, Parser};
pub fn outline(ext: &str, src: &str) -> Option<String> {
    let lang = match ext {
        "py" => tree_sitter_python::LANGUAGE,
        "js" | "jsx" | "mjs" => tree_sitter_javascript::LANGUAGE,
        "ts" => tree_sitter_typescript::LANGUAGE_TYPESCRIPT,
        "tsx" => tree_sitter_typescript::LANGUAGE_TSX,
        "rs" => tree_sitter_rust::LANGUAGE,
        _ => return None,
    };
    let mut parser = Parser::new();
    parser.set_language(&lang.into()).ok()?;
    let tree = parser.parse(src, None)?;
    let mut lines = Vec::new();
    fn visit(n: Node, s: &str, depth: usize, out: &mut Vec<String>) {
        if depth > 100 {
            return;
        }
        let kind = n.kind();
        let body = n.child_by_field_name("body");
        let decl = matches!(
            kind,
            "function_item"
                | "function_definition"
                | "function_declaration"
                | "class_definition"
                | "class_declaration"
                | "method_definition"
                | "struct_item"
                | "impl_item"
                | "enum_item"
                | "trait_item"
                | "interface_declaration"
                | "type_alias_declaration"
                | "import_statement"
                | "import_from_statement"
                | "use_declaration"
                | "mod_item"
                | "lexical_declaration"
                | "variable_declaration"
                | "function_signature_item"
        );
        if decl {
            let end = body.map(|b| b.start_byte()).unwrap_or(n.end_byte());
            let raw = &s[n.start_byte()..end];
            let sig = if matches!(kind, "lexical_declaration" | "variable_declaration") {
                raw.split('=').next().unwrap_or("")
            } else {
                raw
            };
            out.push(format!(
                "{} {}",
                n.start_position().row + 1,
                sig.split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .chars()
                    .take(400)
                    .collect::<String>()
            ));
            if !matches!(
                kind,
                "class_definition"
                    | "class_declaration"
                    | "impl_item"
                    | "trait_item"
                    | "interface_declaration"
                    | "mod_item"
            ) {
                return;
            }
        }
        let mut cur = n.walk();
        for child in n.named_children(&mut cur) {
            visit(child, s, depth + 1, out)
        }
    }
    visit(tree.root_node(), src, 0, &mut lines);
    Some(lines.join("\n"))
}
#[test]
fn signatures() {
    for (ext, s) in [
        ("py", "def foo(a):\n    return SECRET"),
        ("rs", "fn foo(){SECRET();}"),
        ("ts", "function foo(){SECRET()}"),
        ("js", "function foo(){SECRET()}"),
    ] {
        let x = outline(ext, s).unwrap();
        assert!(x.contains("foo") && !x.contains("SECRET"));
    }
}
