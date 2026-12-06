# Project Roadmap

This roadmap describes direction, not promised delivery dates. Priorities may
change based on correctness reports, contributor capacity, and real-world use.

## Near term: correctness and usability

- expand real-repository merge fixtures;
- improve gap and comment placement around moved declarations;
- add property-based tests for three-way invariants;
- improve diagnostics for fallback and conflict causes;
- document upgrade compatibility between releases;
- add good-first-issue examples for new contributors.

## Language support

- finer-grained class-method identity where unambiguous;
- safer handling of overloads and repeated declarations;
- additional Tree-sitter languages through reviewed adapters;
- language-specific import normalization without changing semantics;
- validation using each language's parser or compiler in integration fixtures.

## Performance and scale

- benchmarks for files with many declarations;
- memory profiling for large source files;
- avoid repeated linear ID lookups if profiling justifies indexing;
- fuzzing for parser and merge robustness;
- deterministic behaviour across supported operating systems.

## Git and team workflows

- version compatibility diagnostics;
- optional dry-run and machine-readable merge summaries;
- safer handling of executable upgrades and moved binaries;
- documented monorepo and CI usage;
- release artefacts with reproducible build instructions.

## Longer-term research

- rename detection with conservative confidence rules;
- nested semantic merge units;
- syntax-aware conflict presentation;
- opt-in language-server validation as a separate workflow, never a requirement
  for basic merging;
- empirical comparison against line-based merges on public repositories.

## Non-goals

- autonomous conflict resolution without review;
- uploading source code to external AI or analytics services;
- executing merged programs inside the driver;
- replacing Git's revision and branch management;
- guaranteeing semantic correctness without tests;
- restricting legitimate open-source forks or commercial use.

Proposals should begin with a focused issue containing motivation, examples,
safety trade-offs, and a validation plan.
