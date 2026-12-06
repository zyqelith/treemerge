# Guidance for AI Coding Assistants

## Purpose

treemerge is a Rust CLI and Git merge driver. Correctness and conservative
fallbacks matter more than clever merging. A false conflict is inconvenient;
silently losing source code is a critical defect.

## Required checks

After changing Rust code, run:

```sh
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

For Git integration changes, also run the real-repository integration tests.
Do not weaken tests merely to make an implementation pass.

## Boundaries

- Keep Tree-sitter grammar details in `src/languages/`.
- Keep merge decisions language-independent in `src/merge.rs`.
- Keep process and filesystem concerns in `src/main.rs` and `src/git.rs`.
- Do not add placeholders, unimplemented branches, or silent data-loss paths.
- Do not execute source files being parsed or merged.
- Do not send source, credentials, tokens, or repository data to external APIs.
- Do not modify global Git configuration or unrelated user files.
- Preserve existing `.gitattributes` content outside the managed block.

## Semantic invariants

1. A declaration ID is stable across line movement and body edits.
2. Duplicate IDs are ambiguous and must trigger text fallback.
3. One-sided edits and deletions follow the standard three-way rules.
4. Delete-versus-edit and incompatible add-add cases must conflict.
5. Both-sided edits to one declaration use a localized text merge.
6. Invalid syntax must not be structurally merged.
7. Exit code `0` means clean, `1` means conflict, and `2` means an error.

## Licensing and documentation

All source contributions are AGPL-3.0-or-later. Preserve copyright and license
notices. Do not relicense the project or add closed-source exceptions. The name
and logos are governed by `TRADEMARKS.md`, separately from copyright.

Update `README.md`, `CONTRIBUTING.md`, and tests when behaviour or supported
languages change. Use clear international English in public documentation.
