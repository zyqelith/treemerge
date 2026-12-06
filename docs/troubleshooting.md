# Troubleshooting

## `treemerge` is not found

Confirm that Cargo's binary directory is on PATH:

```sh
cargo install --path .
treemerge --version
```

On Unix-like systems this is commonly `$HOME/.cargo/bin`. On Windows it is
`%USERPROFILE%\.cargo\bin`. Restart the terminal after changing PATH.

## The Windows linker is missing

Install Visual Studio Build Tools with the C++ workload. Use a Developer
PowerShell or call `VC\Auxiliary\Build\vcvars64.bat` in the same `cmd.exe`
process before running Cargo. VS Code alone does not provide the MSVC linker.

## Git reports an unsupported extension

Ensure the installed driver contains `--path %P`:

```sh
git config --local --get merge.treemerge.driver
```

Re-run `treemerge install` from the repository root. Direct CLI calls infer the
language from OURS unless `--path` is supplied.

## The driver is not invoked

Check:

```sh
git check-attr merge -- path/to/file.py
git config --local --get merge.treemerge.driver
```

Confirm that `.gitattributes` is present in the checked-out revision and that
the extension is listed in the managed block.

## The executable moved

The local driver stores an absolute executable path. Reinstall or rebuild at a
stable location, then run `treemerge install` again.

## Unexpected conflict markers

A conflict can be legitimate: both sides may have edited the same declaration,
one side may have deleted it, or unparsed text may overlap. Review BASE, OURS,
and THEIRS before resolving. Do not automatically choose one side for every
conflict.

## Invalid syntax fallback

Tree-sitter syntax errors cause whole-file text merging. Check whether the input
is valid for the selected grammar and extension. TSX must use `.tsx`; plain
TypeScript uses `.ts`, `.mts`, or `.cts`.

## Duplicate declarations

Overloads or repeated declarations can produce duplicate semantic IDs. The
engine intentionally falls back to text merging. A language adapter enhancement
may be needed; do not remove the duplicate safety check.

## Clean merge but broken program

Semantic merging does not type-check or execute the result. Inspect the diff,
compile, and run tests. Report a reproducible case if declarations were lost,
duplicated, or placed incorrectly.

## Reporting an issue

Include:

- treemerge version and commit;
- operating system and Git version;
- minimal BASE, OURS, and THEIRS fixtures;
- expected and actual output;
- command and exit code;
- whether the problem reproduces outside Git.

Remove credentials, proprietary code, and personal information before posting.
