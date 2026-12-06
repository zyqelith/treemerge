//! Semantic three-way merging for source files.
//!
//! The public API is intentionally independent of Git so applications and tests
//! can merge in-memory source text without creating temporary repositories.

pub mod git;
pub mod languages;
pub mod merge;
pub mod syntax;

pub use languages::{Language, LanguageHandler, handler_for_path};
pub use merge::{MergeOutcome, merge};
pub use syntax::{NodeKind, ParseError, SemanticNode, SyntaxTree};
