# Frequently Asked Questions

## Is treemerge a replacement for Git?

No. It is a custom merge driver invoked by Git for selected file extensions.
Git still manages revisions, branches, indexes, and commits.

## Does it use AI or a cloud service?

No. It uses deterministic Tree-sitter parsing and local merge algorithms. It
does not send source code to an AI model or external service.

## Does a clean merge guarantee correct code?

No. It means the implemented structural and textual rules found no conflict.
Always compile, test, and review the result.

## Which languages are supported?

Python, JavaScript, TypeScript, and TSX. See the support matrix in the project
README for exact extensions and declaration types.

## Are class methods merged independently?

Not currently. Top-level classes are semantic units; changes within the same
class use a localized text merge. Finer-grained method identity is a possible
future enhancement.

## What happens with invalid syntax?

The engine falls back to ordinary three-way text merging. Operational failures
such as unsupported files or invalid UTF-8 return exit code `2`.

## Can I use it in a proprietary project?

Yes, using the unmodified tool does not make your source files AGPL-licensed.
Modifying or distributing treemerge itself triggers the AGPL obligations. See
[License compliance](license-compliance.md).

## Can a company offer it as a hosted service?

Yes, but modified versions supporting remote network interaction must comply
with AGPL section 13, including offering corresponding source to remote users.
Trademark and attribution rules also apply.

## Can someone fork and rename it?

Yes. Open-source licensing permits forks and distinct rebranding. A fork must
comply with the AGPL, preserve required notices, avoid misleading official
branding, and follow the trademark policy.

## Does the policy prevent all copying?

No licence can technically prevent copying or independent reimplementation.
The licence establishes legal rights and obligations; enforcement may require
evidence and legal action.

## Does installation change global Git settings?

No. Installation is repository-local and updates only local merge configuration
plus the repository's `.gitattributes` file.

## How do I disable it?

Run `treemerge uninstall` from the repository root. Review and commit the
`.gitattributes` change if the managed block was tracked.

## How can I contribute?

Fork the repository, create a focused branch, add tests, run the required
checks, and open a pull request. See [CONTRIBUTING.md](../CONTRIBUTING.md) and
the [language adapter guide](language-adapters.md).
