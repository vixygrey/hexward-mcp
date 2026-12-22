---
area: map-and-outline
paths: [crates/hexward-index/**]
anchored: false
---

# Map and outline

## Purpose

As a Developer, I want the agent to survey the repository and files cheaply, so that it reads less and understands more.

**Capabilities:** F06

**Milestone:** M0

## Requirements

- **MAP-1:** WHEN the agent calls `map`, THE Grounding_Service MUST return languages, file counts per tier, top-level modules or packages, and likely entry points, within a configured size limit.
  Check: review of task 5.2.
- **MAP-2:** WHEN the agent calls `outline` for a full-tier file, THE Outliner MUST return every line outside the bodies of functions, methods, and other callable symbols with its anchor (signatures, types and their fields, imports, comments, attributes, and top-level statements), and MUST replace each such body with a placeholder naming the symbol's reference and its line count.
  Check: the test for Property 14.
- **MAP-3:** WHEN the agent calls `outline` for a content-tier file, THE Outliner MUST return the first lines up to a configured limit with anchors and a notice that no outline is available.
  Check: review of task 5.2.
- **MAP-4:** THE Outliner MUST include the file token in every outline.
  Check: the test for Property 14.
- **MAP-5:** WHEN the agent calls `outline` for an opaque file, THE Outliner MUST return its path, size, the reason it is opaque, and a hint that the host's native tools can read and write it.
  Check: review of task 5.2.

## Non-goals

- Summaries written by a model.
- Outlines of opaque files.

## Related decisions

- [symbol-references](../decisions/symbol-references.md)
- [no-model-calls](../decisions/no-model-calls.md)

## History

- 2026-12-19: first recorded (#214).
