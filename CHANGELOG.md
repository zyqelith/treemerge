# Changelog

All notable changes to treemerge are documented here. The format follows Keep a
Changelog principles and the project uses semantic versioning.

## [Unreleased]

### Added

- Comprehensive architecture, installation, CLI, merge semantics, adapter,
  testing, troubleshooting, governance, release, compliance, and roadmap guides.
- GitHub issue templates and a pull request template.

### Changed

- Expanded documentation navigation and contributor onboarding.

## [0.1.0] - 2026-12-06

### Added

- Rust command-line merge driver with `merge`, `install`, and `uninstall`.
- Tree-sitter support for Python, JavaScript, TypeScript, and TSX.
- Top-level semantic declaration matching and three-way merging.
- Localized conflict markers and import deduplication.
- Repository-local Git configuration and managed `.gitattributes` rules.
- Unit, CLI, and real Git integration tests.
- Cross-platform CI for Windows, Ubuntu, and macOS.
- AGPL-3.0-or-later licence, attribution NOTICE, and trademark policy.
- Contribution, security, conduct, and AI-assistant guidance.

### Fixed

- Original repository paths passed through `%P` for extensionless Git temporary
  files.
- Git-compatible conflict marker boundaries without final newlines.
- Decorated Python declaration extraction.
- Anchor-based placement of declarations from THEIRS.
- Dedicated TSX grammar selection.

[Unreleased]: https://github.com/zyqelith/treemerge/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/zyqelith/treemerge/releases/tag/v0.1.0
