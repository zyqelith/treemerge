# Testing Strategy

## Required checks

Run before every pull request:

```sh
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo build --release --locked
```

CI runs these checks on Windows, Ubuntu, and macOS.

## Test layers

### Parser unit tests

Located beside language adapters. They verify grammar initialization, semantic
IDs, source ranges, comments, decorators, and language-specific constructs.

### Merge unit tests

Located in `src/merge.rs`. They cover the three-way decision table, ordering,
import normalization, gap handling, conflict boundaries, and safe fallback.

### CLI integration tests

Located in `tests/cli.rs`. They invoke the compiled executable, inspect exit
codes, verify that OURS is overwritten, and check operational errors.

### Git integration tests

Located in `tests/git_integration.rs`. They create isolated temporary
repositories, install the actual driver, create branches, perform real merges,
and verify installation and uninstallation behaviour.

## Writing regression tests

A useful regression test must fail without the fix. Use the smallest source
fixture that demonstrates the behaviour. Assert both the exit/conflict status
and relevant output text. Include edge cases such as no final newline when
testing conflict markers.

Do not weaken an assertion merely because output changed. Determine whether the
new output is correct, then update the implementation or the expected behaviour
with an explanation.

## Manual real-repository test

```sh
git init -b main /tmp/treemerge-manual-test
cd /tmp/treemerge-manual-test
git config user.name "Treemerge Test"
git config user.email "tests@example.invalid"
treemerge install
```

Create a Python base file, commit it, create two branches with independent
functions, and merge. Repeat with both branches editing the same function to
verify localized conflict markers.

On Windows, use a temporary directory under the current workspace and PowerShell
path syntax. Never test against a repository containing uncommitted valuable
work.

## Future testing improvements

- property-based three-way merge tests;
- parser fuzzing and malformed UTF-8 corpora;
- larger real-world open-source merge fixtures;
- benchmark tracking for large files;
- validation of merged output with language compilers and formatters.

These improvements must not replace the focused unit and integration suite.
