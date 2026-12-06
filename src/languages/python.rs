use tree_sitter::{Language, Node};

use crate::syntax::{NodeKind, SemanticNode, declaration_start, field_text};

use super::LanguageHandler;

pub(crate) struct PythonHandler;

impl LanguageHandler for PythonHandler {
    fn name(&self) -> &'static str {
        "Python"
    }

    fn grammar(&self) -> Language {
        tree_sitter_python::LANGUAGE.into()
    }

    fn semantic_node(&self, node: &Node<'_>, source: &str) -> Option<SemanticNode> {
        let declaration = if node.kind() == "decorated_definition" {
            node.named_children(&mut node.walk())
                .find(|child| matches!(child.kind(), "function_definition" | "class_definition"))?
        } else {
            *node
        };
        let (kind, category) = match declaration.kind() {
            "import_statement" | "import_from_statement" | "future_import_statement" => {
                (NodeKind::Import, "import")
            }
            "function_definition" => (NodeKind::Function, "function"),
            "class_definition" => (NodeKind::Class, "class"),
            "expression_statement" => {
                let child = node.named_child(0)?;
                if child.kind() != "assignment" {
                    return None;
                }
                (NodeKind::Constant, "constant")
            }
            _ => return None,
        };

        let identity = if kind == NodeKind::Import {
            normalize_import(&source[declaration.byte_range()])
        } else if kind == NodeKind::Constant {
            let assignment = declaration.named_child(0)?;
            field_text(&assignment, "left", source)?.trim().to_owned()
        } else {
            field_text(&declaration, "name", source)?.to_owned()
        };

        Some(SemanticNode {
            id: format!("{category}:{identity}"),
            kind,
            text: String::new(),
            start_byte: declaration_start(*node, source),
            end_byte: node.end_byte(),
        })
    }
}

fn normalize_import(import: &str) -> String {
    import.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::syntax::SyntaxTree;

    #[test]
    fn extracts_declarations_and_attached_comments() {
        let source = "import os\n\n# greeting\ndef hello():\n    return 'hello'\n";
        let parsed = SyntaxTree::parse(&PythonHandler, source).unwrap();
        assert_eq!(parsed.nodes.len(), 2);
        assert_eq!(parsed.nodes[0].id, "import:import os");
        assert_eq!(parsed.nodes[1].id, "function:hello");
        assert!(parsed.nodes[1].text.starts_with("# greeting\n"));
    }

    #[test]
    fn extracts_decorated_functions_as_semantic_units() {
        let source = "@decorator\ndef hello():\n    return 'hello'\n";
        let parsed = SyntaxTree::parse(&PythonHandler, source).unwrap();
        assert_eq!(parsed.nodes.len(), 1);
        assert_eq!(parsed.nodes[0].id, "function:hello");
        assert_eq!(parsed.nodes[0].text, source.trim_end());
    }
}
