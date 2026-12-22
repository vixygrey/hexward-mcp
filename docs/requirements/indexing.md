---
area: indexing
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
  Check: the test for Property 12.
- **INDEX-2:** The Indexer MUST classify every non-ignored file as exactly one of full (a bundled grammar applies), content (text without a grammar), or opaque (binary, generated, or above the size cap).
  Check: the test for Property 12.
- **INDEX-3:** The Indexer MUST record a file-level BLAKE3 hash for every full and content file, and only the path, size, and modification time for opaque files.
  Check: the tests for Properties 9 and 12.
- **INDEX-4:** The Indexer MUST commit each file's rows as one unit, so that an interrupted indexing run leaves a valid partial index.
  Check: the test for Property 13.
- **INDEX-5:** When indexing resumes after an interruption, the Indexer MUST skip files whose stored hash matches disk.
  Check: the test for Property 13.
- **INDEX-6:** While indexing runs in an interactive terminal, the Onboarding MUST show files indexed, symbols found, and elapsed time.
  Check: review of task 8.4.

## Non-goals

- Parsing opaque files; Hexward tracks them by path, size, and modification time only.
- Indexing files the ignore rules exclude.

## Related decisions

- [tree-sitter-first](../decisions/tree-sitter-first.md)
- [freshness](../decisions/freshness.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/indexing.md).
