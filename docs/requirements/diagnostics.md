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

- **DIAG-1:** THE Diagnostics_Mapper MUST parse output from Rust (cargo JSON), TypeScript (`tsc`), ESLint (JSON), Python (`pytest`), and Go, and a generic `file:line:col: message` form.
  Check: the test for Property 38.
- **DIAG-2:** THE Diagnostics_Mapper MUST map each diagnostic to its file, its enclosing symbol, and the surrounding lines with anchors, recording those lines as served.
  Check: the test for Property 38.
- **DIAG-3:** THE Verifier MUST include mapped diagnostics in verification results instead of raw output when a parser recognizes the output.
  Check: review of task 23.1.
- **DIAG-4:** IF output is not recognized, THEN THE Verifier MUST return the trimmed raw output.
  Check: review of task 23.1.

## Non-goals

- A parser for every tool; unrecognized output comes back trimmed and raw.

## Related decisions

- [line-anchors](../decisions/line-anchors.md)

## History

- 2026-12-19: first recorded (#214).
