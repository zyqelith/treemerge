# Security Policy

## Supported versions

Security fixes are applied to the latest commit on the default branch while the
project is in its `0.x` release series. No older release is guaranteed support.

## Report a vulnerability

Use **Private vulnerability reporting** on the GitHub repository's Security tab
when available. Otherwise, contact a Zyqelith organization maintainer privately
through GitHub. Do not open a public issue containing an exploit, private source
code, credentials, or personal data.

Include:

- the affected commit and operating system;
- a minimal reproduction and expected versus actual behaviour;
- whether the issue can lose source code, execute commands, or cross repository
  boundaries;
- any suggested mitigation.

Maintainers will acknowledge reports as soon as practical, investigate, and
coordinate disclosure with the reporter. Do not test against repositories or
services you do not own.

## Security model

treemerge parses untrusted source text and writes merge results. It must never
execute merged code, invoke a language runtime, access the network, or read Git
credentials. Tree-sitter grammars are native code, so dependency updates and
fuzz testing are important. Installation is limited to repository-local Git
configuration and the repository's `.gitattributes` file.
