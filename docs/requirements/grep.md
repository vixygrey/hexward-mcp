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

- **GREP-1:** WHEN the agent calls `grep`, THE Grep_Engine MUST search live with `grep-searcher` and `grep-regex`, respecting ignore rules and an optional path glob.
  Check: the test for Property 17.
- **GREP-2:** THE Grep_Engine MUST return each matching line with its anchor and the file token.
  Check: the test for Property 17.
- **GREP-3:** THE Grep_Engine MUST search full and content files and skip opaque files.
  Check: the test for Property 17.
- **GREP-4:** IF a pattern fails to compile, THEN THE Grep_Engine MUST return a typed error naming the pattern and the reason.
  Check: review of task 5.6.
- **GREP-5:** WHEN matches exceed the configured limit, THE Grep_Engine MUST return the limit, the total count, and a hint to narrow the search.
  Check: review of task 5.6.

## Non-goals

- An index of file text; every search runs live.
- Searching opaque or local-only files.

## Related decisions

- [line-anchors](../decisions/line-anchors.md)

## History

- 2026-12-19: first recorded (#214).
