---
spec: references
paths: [crates/hexward-index/**]
anchored: false
---

# References

## Purpose

As a Developer, I want the agent to see who calls what, with honest precision, so that it understands the reach of a change.

**Capabilities:** F09

**Milestone:** M0

## Requirements

- **REFS-1:** When the agent calls `refs` for a symbol with a direction (callers, callees, or both) and a depth, the Ref_Graph MUST return the reachable symbols up to that depth.
  Test: `reference_traversal_equals_breadth_first_search`
- **REFS-2:** The Ref_Graph MUST label each returned edge with its resolution.
  Test: `reference_traversal_equals_breadth_first_search`
- **REFS-3:** The Ref_Graph MUST compute traversal with SQLite recursive queries bounded by depth and a configured result limit (default 500 edges).
  Check: inspection, in the review of #54.
- **REFS-4:** When the result limit is reached, the Ref_Graph MUST say so and report how many results were omitted.
  Test: `reference_traversal_equals_breadth_first_search`

## Non-goals

- An exact call graph; edges are labelled by how they were resolved.
- Traversal beyond the requested depth and the configured result limit.

## Related decisions

- [tree-sitter-first](../decisions/tree-sitter-first.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/references.md).
- 2026-12-22: the property Checks name their planned property tests instead of design property numbers, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/references.md).
- 2026-12-23: REFS-3 gives each bound a value or a link, because each requirement should hold one testable behaviour (#227); [the old text](https://github.com/vixygrey/hexward-mcp/blob/03901baf40b7f299c5e03a2c154c1f8a2f1322b8/docs/requirements/references.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/references.md).
