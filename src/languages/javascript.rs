use tree_sitter::{Language, Node};

use crate::syntax::{NodeKind, SemanticNode, declaration_start, field_text};

use super::LanguageHandler;

pub(crate) struct JavaScriptHandler;
pub(crate) struct TypeScriptHandler;
pub(crate) struct TsxHandler;

impl LanguageHandler for JavaScriptHandler {
    fn name(&self) -> &'static str {
        "JavaScript"
    }

    fn grammar(&self) -> Language {
        tree_sitter_javascript::LANGUAGE.into()
    }

    fn semantic_node(&self, node: &Node<'_>, source: &str) -> Option<SemanticNode> {
        semantic_node(node, source)
    }
}

impl LanguageHandler for TypeScriptHandler {
    fn name(&self) -> &'static str {
        "TypeScript"
    }

    fn grammar(&self) -> Language {
        tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()
    }

    fn semantic_node(&self, node: &Node<'_>, source: &str) -> Option<SemanticNode> {
        semantic_node(node, source)
    }
}

impl LanguageHandler for TsxHandler {
    fn name(&self) -> &'static str {
        "TSX"
    }

    fn grammar(&self) -> Language {
        tree_sitter_typescript::LANGUAGE_TSX.into()
    }

    fn semantic_node(&self, node: &Node<'_>, source: &str) -> Option<SemanticNode> {
        semantic_node(node, source)
    }
}

fn semantic_node(node: &Node<'_>, source: &str) -> Option<SemanticNode> {
    let declaration = if node.kind() == "export_statement" {
        node.named_children(&mut node.walk())
            .find(|child| child.kind() != "comment")?
    } else {
        *node
    };

    let (kind, category) = match declaration.kind() {
        "import_statement" => (NodeKind::Import, "import"),
        "function_declaration" | "generator_function_declaration" => {
            (NodeKind::Function, "function")
        }
        "class_declaration" | "abstract_class_declaration" => (NodeKind::Class, "class"),
        "interface_declaration" | "enum_declaration" | "type_alias_declaration" => {
            (NodeKind::Struct, "type")
        }
        "lexical_declaration" | "variable_declaration" => (NodeKind::Constant, "constant"),
        _ => return None,
    };

    let identity = match kind {
        NodeKind::Import => normalize_import(&source[declaration.byte_range()]),
        NodeKind::Constant => declaration_identity(&declaration, source)?,
        _ => field_text(&declaration, "name", source)?.to_owned(),
    };

    Some(SemanticNode {
        id: format!("{category}:{identity}"),
        kind,
        text: String::new(),
        start_byte: declaration_start(*node, source),
        end_byte: node.end_byte(),
    })
}

fn declaration_identity(declaration: &Node<'_>, source: &str) -> Option<String> {
    let mut cursor = declaration.walk();
    let names = declaration
        .named_children(&mut cursor)
        .filter(|child| child.kind() == "variable_declarator")
        .filter_map(|child| field_text(&child, "name", source))
        .collect::<Vec<_>>()
        .join(",");
    (!names.is_empty()).then_some(names)
}

fn normalize_import(import: &str) -> String {
    import
        .trim()
        .trim_end_matches(';')
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace('"', "'")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::syntax::SyntaxTree;

    #[test]
    fn extracts_javascript_and_typescript_symbols() {
        let js = "import x from 'x';\nexport function greet() { return x; }\n";
        let parsed = SyntaxTree::parse(&JavaScriptHandler, js).unwrap();
        assert_eq!(parsed.nodes[1].id, "function:greet");

        let ts = "interface User { name: string }\nconst answer: number = 42;\n";
        let parsed = SyntaxTree::parse(&TypeScriptHandler, ts).unwrap();
        assert_eq!(parsed.nodes[0].id, "type:User");
        assert_eq!(parsed.nodes[1].id, "constant:answer");
    }

    #[test]
    fn parses_tsx_and_normalizes_import_quote_style() {
        let source =
            "import React from \"react\";\nexport function View() { return <main>Hello</main>; }\n";
        let parsed = SyntaxTree::parse(&TsxHandler, source).unwrap();
        assert_eq!(parsed.nodes.len(), 2);
        assert_eq!(parsed.nodes[0].id, "import:import React from 'react'");
        assert_eq!(parsed.nodes[1].id, "function:View");
    }
}
