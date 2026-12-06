mod javascript;
mod python;

use std::path::Path;

use tree_sitter::{Language as Grammar, Node};

use crate::syntax::SemanticNode;

/// File types supported by the semantic merge engine.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Language {
    Python,
    JavaScript,
    TypeScript,
    Tsx,
}

/// Adapter between Tree-sitter syntax and language-independent semantic nodes.
///
/// Implementations must return a unique, deterministic ID for every supported
/// declaration. Returning `None` leaves that syntax in an unparsed text gap.
pub trait LanguageHandler: Send + Sync {
    fn name(&self) -> &'static str;
    fn grammar(&self) -> Grammar;
    fn semantic_node(&self, node: &Node<'_>, source: &str) -> Option<SemanticNode>;
}

#[must_use]
pub fn handler(language: Language) -> &'static dyn LanguageHandler {
    match language {
        Language::Python => &python::PythonHandler,
        Language::JavaScript => &javascript::JavaScriptHandler,
        Language::TypeScript => &javascript::TypeScriptHandler,
        Language::Tsx => &javascript::TsxHandler,
    }
}

#[must_use]
pub fn handler_for_path(path: &Path) -> Option<&'static dyn LanguageHandler> {
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    match extension.as_str() {
        "py" | "pyi" => Some(handler(Language::Python)),
        "js" | "jsx" | "mjs" | "cjs" => Some(handler(Language::JavaScript)),
        "ts" | "mts" | "cts" => Some(handler(Language::TypeScript)),
        "tsx" => Some(handler(Language::Tsx)),
        _ => None,
    }
}

pub const SUPPORTED_EXTENSIONS: &[&str] = &[
    "py", "pyi", "js", "jsx", "mjs", "cjs", "ts", "tsx", "mts", "cts",
];
