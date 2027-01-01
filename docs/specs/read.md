---
spec: read
paths: [crates/hexward-index/**]
anchored: false
---

# Read

## Purpose

As a Developer, I want the agent to read exactly what it needs, so that it spends tokens on the code that matters.

**Capabilities:** F07

**Milestone:** M0

## Requirements

- **READ-1:** When the agent calls `read` with a path and line range, the Grounding_Service MUST return those lines with anchors and the file token.
  Check: inspection, in the review of #52.
- **READ-2:** When the agent calls `read` with a symbol reference (SYMBOL-8), the Grounding_Service MUST return that symbol's full source span with anchors and the file token.
  Check: inspection, in the review of #52.
- **READ-3:** When a requested range exceeds the configured maximum (default 500 lines), the Grounding_Service MUST return that many lines from the start of the range and a notice with a hint to continue.
  Check: inspection, in the review of #52.
- **READ-4:** If the requested path or symbol does not exist, the Grounding_Service MUST return a typed error with up to 5 existing paths or symbol names closest to it by Damerau–Levenshtein (optimal string alignment) distance, ties in lexicographic order.
  Check: inspection, in the review of #52.

## Non-goals

- Reading opaque files; the host's native tools read them (MAP-5).
- Serving local-only files (LOCAL-1).

## Related decisions

- [line-anchors](../decisions/line-anchors.md)
- [symbol-references](../decisions/symbol-references.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/read.md).
- 2026-12-23: READ-3 and READ-4 give each bound a value or a link, because each requirement should hold one testable behaviour (#227); [the old text](https://github.com/vixygrey/hexward-mcp/blob/03901baf40b7f299c5e03a2c154c1f8a2f1322b8/docs/requirements/read.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/read.md).
