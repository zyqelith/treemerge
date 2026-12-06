# Release Process

## Release readiness

Before releasing:

- `main` is synchronized and clean;
- all CI checks pass on Windows, Ubuntu, and macOS;
- user-facing changes are documented;
- new behaviour has regression tests;
- dependencies and security reports have been reviewed;
- the README support matrix and limitations are accurate.

## Versioning

treemerge uses semantic versioning. During `0.x`, minor versions may contain
carefully documented breaking changes. After `1.0`, breaking CLI or merge
behaviour requires a major version.

Update `version` in `Cargo.toml`, then refresh the lockfile:

```sh
cargo check --locked
```

If the lockfile needs a package-version update, run an appropriate Cargo update
command and review the resulting diff rather than editing generated content
manually.

## Changelog

Add a dated section to `CHANGELOG.md` with:

- additions;
- changes;
- fixes;
- deprecations or breaking changes;
- security notes;
- upgrade instructions where needed.

## Validation

```sh
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo build --release --locked
cargo package --allow-dirty
```

Remove `--allow-dirty` for the final clean-tree package check. Inspect the
package contents and ensure no credentials, temporary fixtures, or build output
are included.

## Pull request and tag

1. Open a release pull request.
2. Wait for review and all required checks.
3. Merge using the project's normal merge process.
4. Pull the updated `main`.
5. Create an annotated tag such as `v0.2.0`.
6. Push the tag and create a GitHub release with changelog notes.

```sh
git tag -a v0.2.0 -m "treemerge v0.2.0"
git push origin v0.2.0
```

## Post-release verification

Install from the released source or package in a clean temporary directory,
run `treemerge --version`, and perform a real Git merge smoke test. Update the
installation documentation if artefacts or commands change.

## Security releases

Coordinate privately according to [SECURITY.md](../SECURITY.md). Do not disclose
exploit details before a fix and advisory are ready.
