# Contributing to treemerge

Thank you for improving treemerge. Contributions are accepted under the
project's **AGPL-3.0-or-later** license. By submitting a contribution, you
confirm that you have the right to contribute it under those terms. Do not copy
code from incompatible proprietary or copyleft sources.

## Development setup

Requirements:

- a stable Rust toolchain supported by `Cargo.toml`;
- Git;
- a C compiler and linker required by Tree-sitter (MSVC on Windows);
- Python and Node.js are useful for validating merged fixtures, but are not
  required to compile treemerge.

```sh
git clone https://github.com/zyqelith/treemerge.git
cd treemerge
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo fmt --all --check
```

Run these checks before opening a pull request. Keep changes focused and include
regression tests for every behavioural fix.

## Architecture

- `src/main.rs`: CLI, file I/O, and process exit codes.
- `src/git.rs`: repository-local installation and removal.
- `src/syntax.rs`: parse validation, semantic nodes, and source ranges.
- `src/languages/`: language-specific Tree-sitter adapters, including dedicated
  TypeScript and TSX grammar selection.
- `src/merge.rs`: language-independent three-way merge engine.
- `tests/`: public CLI and real Git integration tests.

The merge engine must not depend on a concrete language. Language adapters must
not invoke Git or write files.

## Add a language

1. Add the appropriate Tree-sitter grammar to `Cargo.toml`. Check that its
   licence is compatible with AGPL-3.0-or-later distribution.
2. Add a variant to `Language` in `src/languages/mod.rs` and map every supported
   extension in `handler_for_path` and `SUPPORTED_EXTENSIONS`.
3. Create `src/languages/<language>.rs` and implement `LanguageHandler`:
   - `name()` returns a human-readable language name;
   - `grammar()` initializes the Tree-sitter grammar;
   - `semantic_node()` recognizes top-level imports, functions, classes,
     structs/types, and constants where meaningful;
   - return a deterministic ID such as `function:name` or `class:name`;
   - preserve exact source ranges and attach contiguous comments/decorators;
   - return `None` for unsupported syntax so it remains in a text gap.
4. Ensure IDs are unique within a file. The parser deliberately rejects
   duplicates and falls back to text merging. Do not silently merge overloaded
   or duplicate declarations unless the adapter can distinguish them safely.
5. Add parser tests and merge tests for independent additions, independent
   edits, deletion, import deduplication, comments, and a true intra-node
   conflict. Include invalid syntax to verify the fallback.
6. Update the support matrix and limitations in `README.md`.

A semantic ID must describe identity, not source location. Never include line
numbers, byte offsets, or declaration bodies in an ID.

## Merge safety rules

- Never discard a one-sided change without a three-way reason.
- Prefer a conflict or text fallback over an uncertain structural decision.
- Preserve source text exactly for declarations selected without modification.
- Keep conflict markers inside the affected declaration whenever possible.
- Return `0` only for a clean merge, `1` only for merge conflicts, and `2` for
  operational failures.
- Do not change global Git configuration. Installation is repository-local.
- Do not add telemetry, network calls, credential handling, or execution of
  merged source code.

## Tests and pull requests

Use small fixtures that fail without the proposed change. Test both clean and
conflicting outcomes, including output text and exit status. For Git behaviour,
create an isolated temporary repository rather than modifying the developer's
actual configuration.

In your pull request, explain the semantic case, the safety trade-offs, and the
commands used to validate it. Update documentation affected by the change.

## Trademarks

The AGPL governs source code. The separate [trademark policy](TRADEMARKS.md)
governs project branding. A fork may use the code under the AGPL but must not
imply that a modified distribution or service is officially endorsed. Preserve
`LICENSE` and `NOTICE`, identify modified versions accurately, and provide the
corresponding source required by the AGPL.
