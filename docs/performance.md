# Performance and Resource Use

## Current model

treemerge reads three complete UTF-8 source files, builds three Tree-sitter
syntax trees, stores semantic nodes and text gaps, and constructs a merged
string. Memory use therefore grows with input size and parse-tree complexity.

The current implementation prioritizes clarity and conservative behaviour over
benchmark-driven optimization.

## Complexity considerations

Semantic IDs are collected in ordered sets and maps. Some declaration lookups
and ordering operations scan vectors linearly. This is acceptable for typical
source files but may become significant for very large generated files.

Do not replace these structures solely on theoretical grounds. Establish a
representative benchmark and profile before optimizing.

## Practical guidance

- avoid running semantic merging on generated minified bundles;
- exclude large generated files with a more specific `.gitattributes` rule;
- keep generated code out of version control where appropriate;
- test upgrades against the largest files in your repository;
- use release builds for performance measurements.

Example override after the managed block:

```gitattributes
path/to/generated.min.js merge=text
```

Review Git attribute precedence and test with `git check-attr merge`.

## Benchmark proposal

A useful benchmark records:

- file size and declaration count;
- language and grammar version;
- clean versus conflicted merge;
- wall-clock time and peak memory;
- operating system, CPU, and treemerge commit;
- correctness assertions for the merged output.

Benchmarks must use non-sensitive redistributable fixtures and must not execute
merged source code.

## Future optimizations

Potential improvements include indexed node lookup, streaming output, reusable
parser instances, and more efficient ordering. Each optimization requires
regression tests demonstrating unchanged merge semantics.
