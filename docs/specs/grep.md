---
spec: grep
paths: [crates/hexward-search/**]
anchored: false
---

# Grep

## Purpose

As a Developer, I want fast literal and regex search, so that the agent finds exact text without reading files.

**Capabilities:** F10

**Milestone:** M0

## Requirements

- **GREP-1:** When the agent calls `grep`, the Grep_Engine MUST search live with `grep-searcher` and `grep-regex`, respecting ignore rules and an optional path glob.
  Test: `grep_equals_a_reference_scan`
- **GREP-2:** The Grep_Engine MUST return each matching line with its anchor and the file token.
  Test: `grep_equals_a_reference_scan`
- **GREP-3:** The Grep_Engine MUST search full and content files and skip opaque files.
  Test: `grep_equals_a_reference_scan`
- **GREP-4:** If a pattern fails to compile, the Grep_Engine MUST return a typed error naming the pattern and the reason.
  Check: inspection, in the review of #55.
- **GREP-5:** When matches exceed the configured limit (default 200), the Grep_Engine MUST return the first that many matches in path order, then line order, the total count, and a hint to narrow the search.
  Check: inspection, in the review of #55.

## Non-goals

- An index of file text; every search runs live.
- Searching opaque or local-only files.

## Related decisions

- [line-anchors](../decisions/line-anchors.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/grep.md).
- 2026-12-22: the property Checks name their planned property tests instead of design property numbers, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/grep.md).
- 2026-12-23: GREP-5 gives each bound a value or a link, because each requirement should hold one testable behaviour (#227); [the old text](https://github.com/vixygrey/hexward-mcp/blob/03901baf40b7f299c5e03a2c154c1f8a2f1322b8/docs/requirements/grep.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/grep.md).
