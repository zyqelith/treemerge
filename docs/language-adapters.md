# Language Adapter Guide

## Adapter contract

A language adapter translates Tree-sitter syntax into language-independent
`SemanticNode` values. It implements `LanguageHandler`:

```rust
pub trait LanguageHandler: Send + Sync {
    fn name(&self) -> &'static str;
    fn grammar(&self) -> tree_sitter::Language;
    fn semantic_node(
        &self,
        node: &tree_sitter::Node<'_>,
        source: &str,
    ) -> Option<SemanticNode>;
}
```

`None` means that the syntax remains in an unparsed text gap. It does not mean
that the declaration should be deleted.

## Add a language

### 1. Select a grammar

Choose a maintained Tree-sitter grammar compatible with the project's AGPL
distribution. Record its version in `Cargo.toml` and commit the updated
`Cargo.lock`.

### 2. Register the language

Update `src/languages/mod.rs`:

- add a `Language` variant;
- map the variant to a static handler;
- map file extensions in `handler_for_path`;
- add extensions to `SUPPORTED_EXTENSIONS`.

Use a separate grammar variant when necessary, as with TypeScript and TSX.

### 3. Extract declarations

Recognize meaningful top-level constructs:

- imports;
- functions;
- classes;
- structs, interfaces, enums, and type aliases;
- constants and variable declarations.

Handle export or decorator wrappers without losing their source text. Attach
contiguous comments and decorators using the shared range helpers.

### 4. Define semantic IDs

IDs must be deterministic and independent of line numbers and bodies:

```text
function:name
class:name
constant:name
type:name
import:normalized statement
```

Do not include byte offsets. Do not silently merge overloaded functions or
same-name declarations unless the adapter can distinguish them safely.
Duplicate IDs trigger text fallback by design.

### 5. Preserve exact text

The selected node text must include the complete declaration and attached
syntax. Do not pretty-print, reformat, normalize indentation, or reconstruct
source from the AST. Normalization belongs in semantic IDs only where safe.

### 6. Add tests

At minimum, cover:

- grammar initialization and extraction;
- comments and decorators;
- independent additions at the same location;
- independent edits to different declarations;
- one-sided deletion;
- delete-versus-edit conflict;
- import deduplication;
- true intra-declaration conflict;
- invalid syntax fallback;
- duplicate-ID fallback.

Run the complete validation commands in [Testing](testing.md).

## Language-specific notes

### Python

Decorated definitions require finding the nested function or class declaration
while retaining the outer node's full range. Assignment identity currently uses
the assignment's left-hand side.

### JavaScript and TypeScript

Export wrappers must retain the entire export statement. Variable declarations
can contain multiple declarators, so their combined identity must be stable.
TypeScript and TSX use different grammars; do not route TSX through the plain
TypeScript grammar.

## When not to add structural support

If a language has significant duplicate declarations, context-sensitive parsing,
or macros whose identity cannot be determined safely, leave those nodes in text
gaps. A smaller reliable adapter is better than an ambitious adapter that loses
code.
