---
spec: indexing
paths: [crates/hexward-index/**]
anchored: false
---

# Indexing and tiers

## Purpose

As a Developer, I want every file in my repository accounted for, so that the agent knows what exists even when Hexward can't parse it.

**Capabilities:** F03

**Milestone:** M0

## Requirements

- **INDEX-1:** The Indexer MUST walk the repository with the `ignore` crate, respecting `.gitignore`, `.ignore`, and the configured exclusions.
  Test: `tier_classification_is_total_and_exclusive`
- **INDEX-2:** The Indexer MUST classify every non-ignored file as exactly one of full (a bundled grammar applies), content (text without a grammar), or opaque (binary, generated, or above the size cap).
  Test: `tier_classification_is_total_and_exclusive`
- **INDEX-3:** The Indexer MUST record a file-level BLAKE3 hash for every full and content file, and only the path, size, and modification time for opaque files.
  Test: `the_index_equals_a_fresh_index`, `tier_classification_is_total_and_exclusive`
- **INDEX-4:** The Indexer MUST commit each file's rows as one unit, so that an interrupted indexing run leaves a valid partial index.
  Test: `interrupted_indexing_converges`
- **INDEX-5:** When indexing resumes after an interruption, the Indexer MUST skip full and content files whose stored hash matches disk and opaque files whose stored size and modification time match, and remove the rows of files no longer present, so that the resumed run records the same rows, apart from row ids, as an uninterrupted run over the current tree.
  Test: `interrupted_indexing_converges`
- **INDEX-6:** While indexing runs in an interactive terminal, the Onboarding MUST show files indexed, symbols found, and elapsed time.
  Check: inspection, in the review of #88.

## Non-goals

- Parsing opaque files; Hexward tracks them by path, size, and modification time only.
- Indexing files the ignore rules exclude.

## Related decisions

- [tree-sitter-first](../decisions/tree-sitter-first.md)
- [freshness](../decisions/freshness.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/indexing.md).
- 2026-12-22: INDEX-5 says how a resumed run gives the same rows as an uninterrupted one, and the property Checks name their planned tests, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/indexing.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/indexing.md).
