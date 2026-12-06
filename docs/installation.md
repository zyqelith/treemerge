# Installation and Git Setup

## Prerequisites

- Git 2.30 or newer is recommended.
- A stable Rust toolchain supported by `Cargo.toml`.
- A native C compiler and linker for Tree-sitter.

### Windows

Install Visual Studio Build Tools with the **Desktop development with C++**
workload. Use a Developer PowerShell or initialize `vcvars64.bat` before the
first build. Rustup normally selects the `stable-x86_64-pc-windows-msvc`
toolchain.

### macOS

Install the Xcode command-line tools:

```sh
xcode-select --install
```

### Linux

Install a C toolchain using your distribution. For Debian or Ubuntu:

```sh
sudo apt-get update
sudo apt-get install build-essential pkg-config
```

## Build from source

```sh
git clone https://github.com/zyqelith/treemerge.git
cd treemerge
cargo build --release --locked
cargo test --all-targets
cargo install --path .
```

Confirm installation:

```sh
treemerge --version
treemerge --help
```

## Configure a repository

Run from the repository root, not a subdirectory:

```sh
cd /path/to/repository
treemerge install
git diff -- .gitattributes
git config --local --get merge.treemerge.driver
git add .gitattributes
git commit -m "Configure treemerge"
```

The installer:

- sets `merge.treemerge.name`;
- sets `merge.treemerge.driver` with `%O`, `%A`, `%B`, and `%P`;
- sets `merge.treemerge.recursive` to `text`;
- adds supported extensions to a managed `.gitattributes` block.

The executable's absolute path is stored in local Git configuration. Re-run
`treemerge install` after moving or replacing that executable.

## Team setup

`.gitattributes` is shared through version control, but Git driver configuration
is local. Every collaborator must install treemerge and run `treemerge install`.
Pin a release or commit for consistent behaviour across a team.

## Verify the setup

Create two branches that add different functions to the same file, then merge:

```sh
git checkout -b semantic-merge-test
# Add one function and commit.
git checkout main
# Add a different function at the same location and commit.
git merge semantic-merge-test
```

Inspect the result and run your project's tests. Delete the test branch after
verification.

## Uninstall

```sh
treemerge uninstall
```

This removes only treemerge's local Git keys and managed attributes block.
Custom rules outside that block are preserved. Review and commit the resulting
`.gitattributes` change if appropriate.

## Updating

```sh
cd /path/to/treemerge
git pull --ff-only
cargo test --all-targets
cargo install --path . --force
```

Re-run `treemerge install` in each repository if the executable path changes.
Review release notes before upgrading a team-wide merge driver.
