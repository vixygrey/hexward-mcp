---
area: anchors
paths: [crates/hexward-edit/**]
anchored: false
---

# Anchors and ledger

## Purpose

As a Developer, I want every edit checked against exactly what the agent saw, so that my work is never overwritten.

**Capabilities:** F11

**Milestone:** M0

## Requirements

- **ANCHOR-1:** WHEN any tool returns file lines, THE Ledger MUST record each line's number and full keyed hash (ANCHOR-8) for the session and THE tool MUST show each line with an anchor `LINE:PREFIX` ([line-anchors](../decisions/line-anchors.md)).
  Check: the test for Property 1.
- **ANCHOR-2:** THE Ledger MUST resolve an anchor only against lines served to that session, by line number and prefix together.
  Check: the test for Property 1.
- **ANCHOR-3:** IF an anchor names a line not served to the session, or its prefix does not match the served hash at that line, THEN THE Ledger MUST reject it with a typed error.
  Check: the test for Property 1.
- **ANCHOR-4:** WHEN an edit is validated, THE Edit_Engine MUST re-hash each target and anchor line on disk and compare it with the served full hash.
  Check: the test for Property 3.
- **ANCHOR-5:** IF a re-hashed line does not match, THEN THE Edit_Engine MUST search within the configured window for exactly one line with the served hash, use it and report the relocation if found, and otherwise reject the edit as stale.
  Check: the test for Property 3.
- **ANCHOR-6:** WHEN Hexward applies a change set, THE Ledger MUST remap every session's served lines in each changed file using the applied diff, dropping entries for removed or replaced lines.
  Check: the test for Property 2.
- **ANCHOR-7:** THE Ledger MUST decide line identity by line position and full hash together, never by prefix alone.
  Check: the test for Property 1.
- **ANCHOR-8:** THE Ledger MUST compute every hash that leaves the Daemon (anchor prefixes and file tokens) as a keyed BLAKE3 hash, with a per-repository key stored outside the repository, readable only by the current user, and never served.
  Check: the test for Property 49.
- **ANCHOR-9:** WHEN a contiguous range of target lines does not match at its served position, THE Edit_Engine MUST relocate the whole range by one offset, only if exactly one offset within the window matches every line in the range, and otherwise reject the edit as stale.
  Check: the test for Property 3.
- **ANCHOR-10:** WHEN a session ends, THE Ledger MUST persist its served lines under the session's label for the configured resume window (default 1 hour), and WHEN a session with that label opens within the window, THE Ledger MUST restore them, dropping every entry for a file whose current file token differs from the persisted one.
  Check: the test for Property 51.

## Non-goals

- Editing lines a session was never served.
- Anchors that other tools can compare; prefixes are keyed per repository.

## Related decisions

- [line-anchors](../decisions/line-anchors.md)

## History

- 2026-12-19: first recorded (#214).
