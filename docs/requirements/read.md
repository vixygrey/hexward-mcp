---
area: read
paths: [crates/hexward-index/**]
anchored: false
---

# Read

## Purpose

As a Developer, I want the agent to read exactly what it needs, so that it spends tokens on the code that matters.

**Capabilities:** F07

**Milestone:** M0

## Requirements

- **READ-1:** WHEN the agent calls `read` with a path and line range, THE Grounding_Service MUST return those lines with anchors and the file token.
  Check: review of task 5.3.
- **READ-2:** WHEN the agent calls `read` with a symbol reference (SYMBOL-8), THE Grounding_Service MUST return that symbol's full source span with anchors and the file token.
  Check: review of task 5.3.
- **READ-3:** WHEN a requested range exceeds the configured maximum, THE Grounding_Service MUST return the maximum and a notice with a hint to continue.
  Check: review of task 5.3.
- **READ-4:** IF the requested path or symbol does not exist, THEN THE Grounding_Service MUST return a typed error with the closest existing matches.
  Check: review of task 5.3.

## Non-goals

- Reading opaque files; the host's native tools read them (MAP-5).
- Serving local-only files (LOCAL-1).

## Related decisions

- [line-anchors](../decisions/line-anchors.md)
- [symbol-references](../decisions/symbol-references.md)

## History

- 2026-12-19: first recorded (#214).
