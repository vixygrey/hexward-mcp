---
area: grep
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
  Check: the property test `grep_equals_a_reference_scan`.
- **GREP-2:** The Grep_Engine MUST return each matching line with its anchor and the file token.
  Check: the property test `grep_equals_a_reference_scan`.
- **GREP-3:** The Grep_Engine MUST search full and content files and skip opaque files.
  Check: the property test `grep_equals_a_reference_scan`.
- **GREP-4:** If a pattern fails to compile, the Grep_Engine MUST return a typed error naming the pattern and the reason.
  Check: review of task 5.6.
- **GREP-5:** When matches exceed the configured limit, the Grep_Engine MUST return the limit, the total count, and a hint to narrow the search.
  Check: review of task 5.6.

## Non-goals

- An index of file text; every search runs live.
- Searching opaque or local-only files.

## Related decisions

- [line-anchors](../decisions/line-anchors.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/grep.md).
- 2026-12-22: the property Checks name their planned property tests instead of design property numbers, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/grep.md).
