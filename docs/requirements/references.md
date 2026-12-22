---
area: references
paths: [crates/hexward-index/**]
anchored: false
---

# References

## Purpose

As a Developer, I want the agent to see who calls what, with honest precision, so that it understands the reach of a change.

**Capabilities:** F09

**Milestone:** M0

## Requirements

- **REFS-1:** WHEN the agent calls `refs` for a symbol with a direction (callers, callees, or both) and a depth, THE Ref_Graph MUST return the reachable symbols up to that depth.
  Check: the test for Property 16.
- **REFS-2:** THE Ref_Graph MUST label each returned edge with its resolution.
  Check: the test for Property 16.
- **REFS-3:** THE Ref_Graph MUST compute traversal with SQLite recursive queries bounded by depth and a configured result limit.
  Check: review of task 5.5.
- **REFS-4:** WHEN the result limit is reached, THE Ref_Graph MUST say so and report how many results were omitted.
  Check: the test for Property 16.

## Non-goals

- An exact call graph; edges are labelled by how they were resolved.
- Traversal beyond the requested depth and the configured result limit.

## Related decisions

- [tree-sitter-first](../decisions/tree-sitter-first.md)

## History

- 2026-12-19: first recorded (#214).
