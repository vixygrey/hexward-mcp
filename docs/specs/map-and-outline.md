---
spec: map-and-outline
paths: [crates/hexward-index/**]
anchored: false
---

# Map and outline

## Purpose

As a Developer, I want the agent to survey the repository and files cheaply, so that it reads less and understands more.

**Capabilities:** F06

**Milestone:** M0

## Requirements

- **MAP-1:** When the agent calls `map`, the Grounding_Service MUST return languages, file counts per tier, top-level modules or packages, and entry points by each language's conventions (such as a `main` function, a `__main__` module, or an entry a package manifest declares), within a configured size limit (default 2,000 estimated tokens).
  Check: inspection, in the review of #51.
- **MAP-2:** When the agent calls `outline` for a full-tier file, the Outliner MUST return every line outside the bodies of functions, methods, and other callable symbols with its anchor (signatures, types and their fields, imports, comments, attributes, and top-level statements), and MUST replace each such body with a placeholder naming the symbol's reference and its line count.
  Test: `outlines_reconstruct_the_file`
- **MAP-3:** When the agent calls `outline` for a content-tier file, the Outliner MUST return the first lines up to a configured limit (default 200 lines) with anchors and a notice that no outline is available.
  Check: inspection, in the review of #51.
- **MAP-4:** The Outliner MUST include the file token in every outline.
  Test: `outlines_reconstruct_the_file`
- **MAP-5:** When the agent calls `outline` for an opaque file, the Outliner MUST return its path, size, the reason it is opaque, and a hint that the host's native tools can read and write it.
  Check: inspection, in the review of #51.

## Non-goals

- Summaries written by a model.
- Outlines of opaque files.

## Related decisions

- [symbol-references](../decisions/symbol-references.md)
- [no-model-calls](../decisions/no-model-calls.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/map-and-outline.md).
- 2026-12-22: the property Checks name their planned property tests instead of design property numbers, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/map-and-outline.md).
- 2026-12-23: MAP-1 and MAP-3 give each bound a value or a link, because each requirement should hold one testable behaviour (#227); [the old text](https://github.com/vixygrey/hexward-mcp/blob/03901baf40b7f299c5e03a2c154c1f8a2f1322b8/docs/requirements/map-and-outline.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/map-and-outline.md).
