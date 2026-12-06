# treemerge

**AST-aware, three-way semantic merging for Git.**

`treemerge` is a Rust command-line merge driver. It uses Tree-sitter to match
top-level declarations by semantic identity rather than line number. Independent
functions, classes, types, constants, and imports can therefore be added or
edited at the same location without producing a false whole-file conflict.

> **Project status:** early MVP. Validate merged output and run your project's
> tests before committing. Semantic merging reduces textual conflicts; it does
> not prove that the resulting program is correct.

## Documentation

The [documentation centre](docs/README.md) contains detailed guides for users,
contributors, maintainers, and distributors:

- [Installation](docs/installation.md) and [CLI reference](docs/cli.md)
- [Architecture](docs/architecture.md) and [merge semantics](docs/merge-semantics.md)
- [Examples](docs/examples.md), [FAQ](docs/faq.md), and [troubleshooting](docs/troubleshooting.md)
- [Language adapters](docs/language-adapters.md) and [testing](docs/testing.md)
- [Governance](docs/governance.md), [releases](docs/releasing.md), and [roadmap](docs/roadmap.md)
- [Licence compliance](docs/license-compliance.md) and [changelog](CHANGELOG.md)

## Supported languages

| Language | Extensions | Top-level declarations |
| --- | --- | --- |
| Python | `.py`, `.pyi` | imports, functions, classes, assignments |
| JavaScript | `.js`, `.jsx`, `.mjs`, `.cjs` | imports, functions, classes, variables |
| TypeScript | `.ts`, `.tsx`, `.mts`, `.cts` | JavaScript declarations plus interfaces, enums, and type aliases |

TSX uses Tree-sitter's dedicated TSX grammar. Invalid or ambiguous syntax falls
back to ordinary three-way text merging.

## How it works

1. Parse `BASE` (`%O`), `OURS` (`%A`), and `THEIRS` (`%B`) with Tree-sitter.
2. Extract top-level declarations and deterministic semantic IDs.
3. Match declarations across all three versions.
4. Keep one-sided additions, edits, and deletions without a line-number conflict.
5. Deduplicate identical imports through their semantic IDs, including
   JavaScript imports that differ only in quote style or a trailing semicolon.
6. If both sides change the same declaration differently, run a line-based
   three-way merge only within that declaration.
7. Write standard `<<<<<<< ours`, `=======`, and `>>>>>>> theirs` markers and
   return exit code `1` when manual resolution is required.

Invalid syntax, duplicate semantic IDs, unsupported extensions, and non-UTF-8
input are handled conservatively. Parse failures use a whole-file text merge;
I/O and unsupported-file errors return exit code `2` so Git can report the
failure rather than silently accepting a lossy merge.

## Project layout

```text
treemerge/
├── .github/
│   ├── ISSUE_TEMPLATE/
│   ├── pull_request_template.md
│   └── workflows/ci.yml
├── docs/
│   ├── examples/
│   └── README.md
├── src/
│   ├── languages/
│   │   ├── javascript.rs
│   │   ├── mod.rs
│   │   └── python.rs
│   ├── git.rs
│   ├── lib.rs
│   ├── main.rs
│   ├── merge.rs
│   └── syntax.rs
├── tests/
│   ├── cli.rs
│   └── git_integration.rs
├── .gitignore
├── AGENTS.md
├── Cargo.lock
├── Cargo.toml
├── CHANGELOG.md
├── CODE_OF_CONDUCT.md
├── CONTRIBUTING.md
├── LICENSE
├── NOTICE
├── README.md
├── SECURITY.md
└── TRADEMARKS.md
```

## Build and test

Install [Rust](https://rustup.rs/) and Git. On Windows, Tree-sitter also needs
the MSVC C++ build tools.

```sh
git clone https://github.com/zyqelith/treemerge.git
cd treemerge
cargo build --release
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo fmt --all --check
```

Install the executable on your PATH:

```sh
cargo install --path .
treemerge --help
```

## Use in a real Git repository

Run the installer from the **repository root**:

```sh
cd /path/to/your/repository
treemerge install
git add .gitattributes
git commit -m "Configure treemerge merge driver"
```

The command writes repository-local settings equivalent to:

```ini
[merge "treemerge"]
    name = AST-aware semantic merge
    driver = "treemerge" merge %O %A %B --path %P
    recursive = text
```

It also adds a clearly marked block to `.gitattributes`:

```gitattributes
# BEGIN TREEMERGE MANAGED
*.py merge=treemerge
*.pyi merge=treemerge
*.js merge=treemerge
*.jsx merge=treemerge
*.mjs merge=treemerge
*.cjs merge=treemerge
*.ts merge=treemerge
*.tsx merge=treemerge
*.mts merge=treemerge
*.cts merge=treemerge
# END TREEMERGE MANAGED
```

Every collaborator must install a compatible `treemerge` binary and run
`treemerge install`; `.gitattributes` selects the driver but does not install it.
The installer records the absolute executable path in local Git configuration.

To try a direct merge without Git:

```sh
treemerge merge base.py ours.py theirs.py
# The result is written to ours.py.
echo $?
```

Exit codes are `0` for a clean merge, `1` for conflicts, and `2` for operational
errors. On PowerShell, inspect `$LASTEXITCODE` instead of `$?`.

To remove the local driver and its managed attributes block:

```sh
treemerge uninstall
```

Custom `.gitattributes` rules outside the managed block are preserved.

## Example

Both branches append a different function after the same original line:

```python
# OURS
def ours():
    return 1
```

```python
# THEIRS
def theirs():
    return 2
```

A line-based merge can report overlapping additions. `treemerge` identifies
`function:ours` and `function:theirs` as distinct declarations and includes both.
If both branches instead change the body of `function:ours` differently, only
that function receives conflict markers.

## Current limitations

- Only top-level declarations are semantic merge units. Methods inside a class
  are merged textually when both sides modify that class.
- Renaming a declaration changes its identity and can produce a conflict.
- Multiple declarations with the same extracted ID trigger the safe text
  fallback rather than an ambiguous structural merge.
- Unparsed statements and comments between declarations are merged as text.
- Declaration ordering primarily follows OURS. Unique declarations from THEIRS
  are inserted beside their nearest surviving neighbours.
- Tree-sitter parses syntax; it does not perform type checking or prove runtime
  behaviour. Always review the result and run tests.

## Open-source license, network use, and trademarks

Source code is available under **GNU AGPL-3.0-or-later**. See [LICENSE](LICENSE).
Modified versions distributed to others must comply with the AGPL. If a modified
version supports remote network interaction, section 13 requires offering its
corresponding source to remote users. This applies to cloud and SaaS providers;
there is no closed-source SaaS exception.

The [trademark policy](TRADEMARKS.md) separately protects the project name and
logos from misleading use. Modified products must use distinct, non-confusing
branding, retain [NOTICE](NOTICE) and licence notices, identify themselves as
unofficial modifications, and link to both the original project and the exact
modified corresponding source. Commercial use, forks, and independent compatible
implementations remain permitted. Copyright and trademark policies cannot stop
independent reimplementation or guarantee enforcement in every jurisdiction.

## Contributing and security

See [CONTRIBUTING.md](CONTRIBUTING.md) for development and language-adapter
instructions. Please report vulnerabilities privately as described in
[SECURITY.md](SECURITY.md). Participation is governed by the
[Code of Conduct](CODE_OF_CONDUCT.md).
