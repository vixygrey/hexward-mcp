---
spec: structural-index
paths: [crates/hexward-index/**]
anchored: false
---

# Structural index

## Purpose

As a Developer, I want the agent to see my code as symbols and references, so that it stops guessing names.

**Capabilities:** F04

**Milestone:** M0

## Requirements

- **SYMBOL-1:** When the Indexer indexes a full-tier file, the Indexer MUST record each symbol's key, kind, name, signature, span, and body hash ([symbol-keys](../decisions/symbol-keys.md)).
  Test: `the_index_equals_a_fresh_index`
- **SYMBOL-2:** The Indexer MUST record references with the source symbol, the target name, an optional resolved target symbol, and a resolution label of `exact`, `name_match`, or `unresolved`.
  Check: inspection, in the review of #42.
- **SYMBOL-3:** The Indexer MUST record each file's imports.
  Check: inspection, in the review of #42.
- **SYMBOL-4:** When a file is re-indexed, the Indexer MUST keep the row of every symbol whose key still exists, update its span and body hash, delete rows for keys that no longer exist, and insert rows for new keys.
  Test: `stable_keys_survive_re_indexing`
- **SYMBOL-5:** When a deleted and an inserted symbol in one re-index share a body hash, the Indexer MUST record a rename and keep the row.
  Test: `stable_keys_survive_re_indexing`
- **SYMBOL-6:** The Hexward binary MUST statically link the curated grammar set named in [tree-sitter-first](../decisions/tree-sitter-first.md).
  Check: inspection, in the review of #42.
- **SYMBOL-7:** The Indexer MUST mark exported symbols, so that public API changes can be detected.
  Check: inspection, in the review of #42.
- **SYMBOL-8:** The Indexer MUST give every symbol a reference of the form `PATH#SCOPE.NAME`, with `[n]` after the name when its ordinal is not zero ([symbol-references](../decisions/symbol-references.md)).
  Test: `symbol_references_round_trip`
- **SYMBOL-9:** When a tool result mentions a symbol, the MCP_Adapter MUST include the symbol's reference (SYMBOL-8, [symbol-references](../decisions/symbol-references.md)).
  Test: `symbol_references_round_trip`

## Non-goals

- Type-checked resolution through language servers; every reference carries a label saying how it was resolved.
- Indexing dependencies outside the repository.

## Related decisions

- [symbol-keys](../decisions/symbol-keys.md)
- [symbol-references](../decisions/symbol-references.md)
- [tree-sitter-first](../decisions/tree-sitter-first.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/structural-index.md).
- 2026-12-22: the property Checks name their planned property tests instead of design property numbers, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/structural-index.md).
- 2026-12-23: SYMBOL-9 split out of SYMBOL-8, because each requirement should hold one testable behaviour (#227); [the old text](https://github.com/vixygrey/hexward-mcp/blob/03901baf40b7f299c5e03a2c154c1f8a2f1322b8/docs/requirements/structural-index.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/structural-index.md).
