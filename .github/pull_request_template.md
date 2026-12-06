## Summary

Describe the change and link the relevant issue.

## Behaviour and safety

Explain the effect on merge semantics, CLI compatibility, Git configuration, or
documentation. Identify fallback behaviour and any migration steps.

## Tests

- [ ] `cargo fmt --all --check`
- [ ] `cargo clippy --all-targets -- -D warnings`
- [ ] `cargo test --all-targets`
- [ ] `cargo build --release --locked`
- [ ] Documentation-only change; Rust checks are not applicable

List additional manual or real-repository verification.

## Documentation

- [ ] Updated affected guides and support matrix
- [ ] Added regression tests for behavioural changes
- [ ] Confirmed that no credentials, private source, or temporary files are included
