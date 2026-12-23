---
area: diagnostics
paths: [crates/hexward-insight/**]
anchored: false
---

# Edit-ready diagnostics

## Purpose

As a Developer, I want build and test failures handed to the agent in a form it can act on immediately.

**Capabilities:** F29

**Milestone:** M3

## Requirements

- **DIAG-1:** The Diagnostics_Mapper MUST parse output from Rust (cargo JSON), TypeScript (`tsc`), ESLint (JSON), Python (`pytest`), and Go, and a generic `file:line:col: message` form.
  Check: the property test `diagnostics_map_to_real_anchors`.
- **DIAG-2:** The Diagnostics_Mapper MUST map each diagnostic to its file, its enclosing symbol, and the surrounding lines with anchors, recording those lines as served.
  Check: the property test `diagnostics_map_to_real_anchors`.
- **DIAG-3:** The Verifier MUST include mapped diagnostics in verification results instead of raw output when a parser recognizes the output.
  Check: review of task 23.1.
- **DIAG-4:** If output is not recognized, the Verifier MUST return the trimmed raw output.
  Check: review of task 23.1.

## Non-goals

- A parser for every tool; unrecognized output comes back trimmed and raw.

## Related decisions

- [line-anchors](../decisions/line-anchors.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/diagnostics.md).
- 2026-12-22: the property Checks name their planned property tests instead of design property numbers, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/diagnostics.md).
