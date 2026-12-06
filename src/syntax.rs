use std::fmt;

use thiserror::Error;
use tree_sitter::{Node, Parser};

use crate::languages::LanguageHandler;

/// Broad syntactic categories understood by the merge engine.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NodeKind {
    Import,
    Function,
    Class,
    Struct,
    Constant,
    Other,
}

/// A top-level declaration and its exact source representation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SemanticNode {
    /// Stable identity within a language, such as `function:calculate`.
    pub id: String,
    pub kind: NodeKind,
    /// Exact source bytes, including attached comments and decorators.
    pub text: String,
    /// Byte range of the declaration, excluding attached comments.
    pub start_byte: usize,
    pub end_byte: usize,
}

/// A parsed file split into declarations and the text between declarations.
#[derive(Debug)]
pub struct SyntaxTree {
    pub nodes: Vec<SemanticNode>,
    pub gaps: Vec<String>,
    pub trailing: String,
}

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("Tree-sitter could not initialize the {language} grammar")]
    Grammar { language: &'static str },
    #[error("Tree-sitter could not parse the {language} source")]
    Parser { language: &'static str },
    #[error("the {language} source contains syntax errors; use the text merge fallback")]
    Syntax { language: &'static str },
    #[error("duplicate semantic identifier `{id}` in {language} source")]
    DuplicateId { language: &'static str, id: String },
}

impl SyntaxTree {
    /// Parse a complete file and reject ambiguous or invalid syntax.
    ///
    /// # Errors
    ///
    /// Returns an error when grammar initialization or parsing fails, the
    /// source contains syntax errors, or two declarations share a semantic ID.
    pub fn parse(handler: &dyn LanguageHandler, source: &str) -> Result<Self, ParseError> {
        let language = handler.name();
        let mut parser = Parser::new();
        parser
            .set_language(&handler.grammar())
            .map_err(|_| ParseError::Grammar { language })?;
        let tree = parser
            .parse(source, None)
            .ok_or(ParseError::Parser { language })?;
        if tree.root_node().has_error() {
            return Err(ParseError::Syntax { language });
        }

        let mut nodes = Vec::new();
        let mut cursor = tree.root_node().walk();
        for child in tree.root_node().named_children(&mut cursor) {
            if let Some(mut node) = handler.semantic_node(&child, source) {
                source[node.start_byte..node.end_byte].clone_into(&mut node.text);
                if nodes
                    .iter()
                    .any(|existing: &SemanticNode| existing.id == node.id)
                {
                    return Err(ParseError::DuplicateId {
                        language,
                        id: node.id,
                    });
                }
                nodes.push(node);
            }
        }
        nodes.sort_by_key(|node| node.start_byte);

        let mut gaps = Vec::with_capacity(nodes.len() + 1);
        let mut previous_end = 0;
        for node in &nodes {
            gaps.push(source[previous_end..node.start_byte].to_owned());
            previous_end = node.end_byte;
        }
        let trailing = source[previous_end..].to_owned();

        Ok(Self {
            nodes,
            gaps,
            trailing,
        })
    }

    #[must_use]
    pub fn node(&self, id: &str) -> Option<&SemanticNode> {
        self.nodes.iter().find(|node| node.id == id)
    }
}

/// Return the source text for a named child field.
pub(crate) fn field_text<'a>(node: &Node, field: &str, source: &'a str) -> Option<&'a str> {
    node.child_by_field_name(field)
        .map(|child| &source[child.byte_range()])
}

/// Include contiguous comments and decorators immediately above a declaration.
pub(crate) fn declaration_start(node: Node, source: &str) -> usize {
    let mut start = node.start_byte();
    let mut current = node;
    while let Some(previous) = current.prev_named_sibling() {
        if !matches!(previous.kind(), "comment" | "decorator") {
            break;
        }
        let between = &source[previous.end_byte()..current.start_byte()];
        if between.bytes().filter(|byte| *byte == b'\n').count() > 1 {
            break;
        }
        start = previous.start_byte();
        current = previous;
    }
    start
}

impl fmt::Display for NodeKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", format!("{self:?}").to_lowercase())
    }
}
