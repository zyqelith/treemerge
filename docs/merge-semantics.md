# Merge Semantics

## Inputs and output

A merge has three inputs:

- **BASE**: the common ancestor (`%O`);
- **OURS**: the current branch and output file (`%A`);
- **THEIRS**: the other branch (`%B`).

The result overwrites OURS. Exit code `0` means clean, `1` means conflicts, and
`2` means an operational error.

## Fast paths

| Condition | Result | Conflict |
| --- | --- | --- |
| OURS equals THEIRS | OURS | No |
| BASE equals OURS | THEIRS | No |
| BASE equals THEIRS | OURS | No |

These paths preserve the selected input exactly and do not require parsing.

## Declaration decision table

Let `—` mean that a declaration is absent.

| BASE | OURS | THEIRS | Resolution |
| --- | --- | --- | --- |
| A | A | A | Keep A |
| A | B | B | Keep B |
| A | A | B | Keep B |
| A | B | A | Keep B |
| A | B | C | Three-way text merge inside the declaration |
| A | — | A | Delete cleanly |
| A | A | — | Delete cleanly |
| A | — | B | Delete-versus-edit conflict |
| A | B | — | Edit-versus-delete conflict |
| — | B | — | Keep our addition |
| — | — | C | Keep their addition |
| — | B | B | Keep the identical addition once |
| — | B | C | Add-add conflict unless an import normalization rule applies |

Different letters represent different source text for the same semantic ID.

## Semantic identity

Identity is based on declaration type and name, not location. Examples:

```text
function:calculate
class:User
constant:MAX_RETRIES
import:import os
type:User
```

Moving a declaration does not change its ID. Renaming it does. Duplicate IDs in
one input are ambiguous and cause whole-file text fallback.

## Localized conflicts

When both sides modify the same declaration differently, treemerge runs a
line-based three-way merge using only that declaration's BASE, OURS, and THEIRS
text. Other declarations remain structurally merged.

```text
def calculate():
<<<<<<< ours
    return 10
=======
    return 100
>>>>>>> theirs
```

Conflict markers use Git-compatible line boundaries, including when an input
has no final newline.

## Imports

Imports use normalized semantic IDs. Identical imports are emitted once.
JavaScript normalization ignores quote style and a trailing semicolon. This is
not a general import formatter: aliases, module names, and imported symbols
remain significant.

## Declaration ordering

The engine starts with OURS order. For each unique declaration from THEIRS, it:

1. looks for the next surviving declaration from THEIRS and inserts before it;
2. otherwise looks for the previous surviving declaration and inserts after it;
3. otherwise uses a BASE anchor or appends conservatively.

This preserves neighbourhood relationships better than appending every new
declaration at end-of-file.

## Gaps and comments

Unparsed text is stored in gaps keyed by surrounding declarations. Contiguous
comments and decorators immediately above a declaration are attached to it.
Other comments, shebangs, directives, expressions, and blank lines remain in
text gaps and are merged separately.

## Fallback rules

Whole-file text merging is used when any input has:

- a Tree-sitter syntax error;
- duplicate semantic IDs;
- a parser initialization or parsing failure.

Unsupported extensions, binary files, invalid UTF-8, and I/O failures return an
operational error instead of silently producing a merge.

## Correctness limits

A clean result can still be semantically invalid. Examples include two new
functions calling incompatible APIs, changed type assumptions, or import side
effects. Always inspect the diff, compile where applicable, and run the target
project's tests.
