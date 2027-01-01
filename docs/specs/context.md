---
spec: context
paths: [crates/hexward-insight/**]
anchored: false
---

# Budgeted context

## Purpose

As a Developer, I want the agent to get the most useful context for a task in one call, without blowing its budget.

**Capabilities:** F30

**Milestone:** M3

## Requirements

- **CONTEXT-1:** When the agent calls `context` with a target (symbol, file, or anchor) and a token budget, the Context_Builder MUST return the target's source, outlines of its direct callers and callees, related tests, and the commits touching it among those CONTEXT-5 keeps, ranked by relevance.
  Check: inspection, in the review of #151.
- **CONTEXT-2:** The Context_Builder MUST estimate tokens with the reference tokenizer (`cl100k_base`), return the longest prefix of its ranking whose items' estimated tokens sum to at most the budget, and label the token count as an estimate.
  Test: `context_fits_its_budget`
- **CONTEXT-3:** The Context_Builder MUST report which items were omitted and, for each, the smallest budget at which it would be included.
  Test: `context_fits_its_budget`
- **CONTEXT-4:** The Context_Builder MUST rank deterministically from reference distance, resolution, and the change history CONTEXT-5 keeps.
  Test: `context_fits_its_budget`
- **CONTEXT-5:** The Context_Builder MUST draw recent change history from per-file commit records that the Indexer keeps for the last configured number of commits (default 500), read with `gitoxide` and updated when `HEAD` moves.
  Check: inspection, in the review of #151.

## Non-goals

- Exact token counts; the reference tokenizer gives an estimate.
- Embeddings or vector search.

## Related decisions

- [no-model-calls](../decisions/no-model-calls.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/context.md).
- 2026-12-22: CONTEXT-2 returns the longest prefix of the ranking that fits, CONTEXT-3 reports the smallest budget that includes each omitted item, and the property Checks name their planned tests, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/context.md).
- 2026-12-23: CONTEXT-1, CONTEXT-2, and CONTEXT-4 give each bound a value or a link, because each requirement should hold one testable behaviour (#227); [the old text](https://github.com/vixygrey/hexward-mcp/blob/03901baf40b7f299c5e03a2c154c1f8a2f1322b8/docs/requirements/context.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/context.md).
