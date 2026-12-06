# Governance and Maintainership

## Project stewardship

The Zyqelith organization stewards treemerge. Maintainers review changes,
protect merge correctness, coordinate releases, and enforce community policies.
The project welcomes independent contributors and evidence-based disagreement.

## Decision-making

Routine changes are approved through pull request review. Significant changes
to merge semantics, public CLI behaviour, licensing, trademarks, security
policy, or governance require explicit maintainer approval and clear
documentation.

When consensus is not immediate, maintainers consider:

1. correctness and avoidance of source loss;
2. backward compatibility and migration cost;
3. test evidence and reproducibility;
4. simplicity and maintainability;
5. security, privacy, and licence compatibility.

## Maintainer responsibilities

- review contributions respectfully and promptly when practical;
- require appropriate tests and documentation;
- keep dependencies and CI healthy;
- coordinate vulnerability disclosure;
- avoid undisclosed conflicts of interest;
- preserve the project's open-source licence and attribution commitments.

## Becoming a maintainer

Sustained, high-quality contributions, sound judgement, and constructive
collaboration are the basis for maintainership. Existing organization
maintainers decide invitations. Write access is never granted solely on the
basis of a single pull request or a request for access.

## Releases

Maintainers follow [Release process](releasing.md). No contributor should tag,
publish, or merge a release solely because local tests pass; required CI and
review must also pass.

## Policy changes

Licensing and trademark changes require careful review because additional
restrictions may conflict with open-source rights. Documentation must not claim
that forks, commercial use, or independent implementation can be prohibited
when the licence permits them.

## Code of Conduct

The [Code of Conduct](../CODE_OF_CONDUCT.md) applies to maintainers and
contributors. Maintainers involved in a report must recuse themselves.

## Project continuity

Important operational knowledge belongs in public documentation where possible.
Security reports and credentials are exceptions. The project should avoid
depending on one maintainer's private infrastructure or accounts.
