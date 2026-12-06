# System Architecture

## Purpose

treemerge is a local command-line program that performs conservative three-way
merges of source code. It combines Tree-sitter syntax trees with a conventional
line-based merge for ambiguous regions. It does not contact a server, execute
merged code, or require language runtimes.

## Component overview

```mermaid
flowchart LR
    Git[Git merge] --> CLI[CLI and file I/O]
    CLI --> Registry[Language registry]
    Registry --> Adapter[Language adapter]
    Adapter --> TS[Tree-sitter parser]
    TS --> Extractor[Semantic node extractor]
    Extractor --> Engine[Three-way merge engine]
    Engine --> Text[Localized text merge]
    Engine --> Output[Merged OURS file]
    CLI --> Installer[Git install and uninstall]
```

| Module | Responsibility |
| --- | --- |
| `src/main.rs` | Parse CLI arguments, read UTF-8 files, select a language, write OURS, and return process status. |
| `src/git.rs` | Configure repository-local Git settings and maintain the managed `.gitattributes` block. |
| `src/languages/` | Select grammars and translate top-level Tree-sitter nodes into semantic declarations. |
| `src/syntax.rs` | Validate parse trees, reject duplicate IDs, and preserve declaration and gap ranges. |
| `src/merge.rs` | Apply three-way rules, order declarations, merge gaps, and produce conflicts. |
| `tests/` | Verify the public CLI and actual Git driver integration. |

## Data model

A `SemanticNode` contains:

- a deterministic semantic ID, such as `function:calculate`;
- a broad `NodeKind`;
- exact source text, including attached comments and decorators;
- byte offsets into the original source.

A `SyntaxTree` contains the ordered semantic nodes and the unparsed text gaps
between them. Gaps preserve shebangs, standalone comments, directives,
expressions, blank lines, and trailing whitespace.

## Merge pipeline

1. **Fast paths:** if both sides match, or one side matches BASE, return the
   appropriate input byte-for-byte.
2. **Parse:** parse BASE, OURS, and THEIRS independently.
3. **Validate:** reject syntax errors and duplicate semantic IDs.
4. **Match:** match declarations by ID, never by line number.
5. **Resolve:** apply the three-way decision table in
   [Merge semantics](merge-semantics.md).
6. **Order:** begin with OURS order and insert unique declarations from THEIRS
   beside their nearest surviving neighbours.
7. **Merge gaps:** merge unparsed text using surrounding declaration anchors.
8. **Write:** replace OURS and return clean, conflicted, or error status.

## Safety model

The engine prefers a conflict or text fallback over an uncertain structural
choice. It does not infer runtime correctness. A clean merge means that the
implemented textual and structural rules found no conflict—not that the program
compiles, passes tests, or behaves as intended.

## Extension boundaries

Language-specific knowledge belongs in adapters. The merge engine must remain
language-independent. Git and filesystem operations must stay outside language
adapters. This separation allows contributors to add grammars without changing
the core three-way algorithm.

## Threat boundaries

Input files are untrusted. Tree-sitter grammars are native dependencies and must
be kept updated. The application must not evaluate source text, load arbitrary
plugins, invoke shells based on file contents, access credentials, or transmit
source code. See the [Security policy](../SECURITY.md).
