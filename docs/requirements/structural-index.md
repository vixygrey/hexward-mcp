---
area: structural-index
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
  Check: the test for Property 9.
- **SYMBOL-2:** The Indexer MUST record references with the source symbol, the target name, an optional resolved target symbol, and a resolution label of `exact`, `name_match`, or `unresolved`.
  Check: review of task 3.2.
- **SYMBOL-3:** The Indexer MUST record each file's imports.
  Check: review of task 3.2.
- **SYMBOL-4:** When a file is re-indexed, the Indexer MUST keep the row of every symbol whose key still exists, update its span and body hash, delete rows for keys that no longer exist, and insert rows for new keys.
  Check: the test for Property 10.
- **SYMBOL-5:** When a deleted and an inserted symbol in one re-index share a body hash, the Indexer MUST record a rename and keep the row.
  Check: the test for Property 10.
- **SYMBOL-6:** The Hexward binary MUST statically link the curated grammar set named in [tree-sitter-first](../decisions/tree-sitter-first.md).
  Check: review of task 3.2.
- **SYMBOL-7:** The Indexer MUST mark exported symbols, so that public API changes can be detected.
  Check: review of task 3.2.
- **SYMBOL-8:** The Indexer MUST give every symbol a reference of the form `PATH#SCOPE.NAME`, with `[n]` after the name when its ordinal is not zero, and every tool result that mentions a symbol MUST include its reference ([symbol-references](../decisions/symbol-references.md)).
  Check: the test for Property 50.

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
