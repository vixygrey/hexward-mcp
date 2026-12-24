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

- **ANCHOR-1:** When any tool returns file lines, the Ledger MUST record each line's number and full keyed hash (ANCHOR-8) for the session ([line-anchors](../decisions/line-anchors.md)).
  Check: the property test `anchors_address_duplicate_lines_exactly`.
- **ANCHOR-2:** The Ledger MUST resolve an anchor only against lines served to that session, by line number and prefix together.
  Check: the property test `anchors_address_duplicate_lines_exactly`.
- **ANCHOR-3:** If an anchor names a line not served to the session, or its prefix does not match the served hash at that line, the Ledger MUST reject it with a typed error.
  Check: the property test `anchors_address_duplicate_lines_exactly`.
- **ANCHOR-4:** When an edit is validated, the Edit_Engine MUST re-hash each target and anchor line on disk and compare it with the served full hash.
  Check: the property test `stale_edits_are_rejected_or_uniquely_relocated`.
- **ANCHOR-5:** If a re-hashed single target line does not match, the Edit_Engine MUST search at offsets from −20 to +20 lines inclusive by default (the configured window) for exactly one line with the served hash, use it and report the relocation if found, and otherwise reject the edit as stale.
  Check: the property test `stale_edits_are_rejected_or_uniquely_relocated`.
- **ANCHOR-6:** When Hexward applies a change set, the Ledger MUST remap every session's served lines in each changed file using the applied diff, dropping entries for removed or replaced lines.
  Check: the property test `served_positions_stay_true_after_edits`.
- **ANCHOR-7:** The Ledger MUST decide line identity by line position and full hash together, never by prefix alone.
  Check: the property test `anchors_address_duplicate_lines_exactly`.
- **ANCHOR-8:** The Ledger MUST compute every hash that leaves the Daemon (anchor prefixes and file tokens) as a keyed BLAKE3 hash, with a per-repository key stored outside the repository, readable only by the current user, and never served.
  Check: the property test `served_hashes_are_keyed`.
- **ANCHOR-9:** When a contiguous range of target lines does not match at its served position, the Edit_Engine MUST relocate the whole range by one offset, only if exactly one offset within the window ANCHOR-5 uses matches every line in the range, and otherwise reject the edit as stale.
  Check: the property test `stale_edits_are_rejected_or_uniquely_relocated`.
- **ANCHOR-10:** When a session ends, the Ledger MUST persist its served lines under the session's label for the configured resume window (default 1 hour).
  Check: the property test `resumed_ledgers_match_disk`.
- **ANCHOR-11:** When any tool returns file lines, the tool MUST show each line with an anchor `LINE:PREFIX`, where PREFIX is the leading hex characters of the line's keyed hash, 4 by default ([line-anchors](../decisions/line-anchors.md)).
  Check: the property test `anchors_address_duplicate_lines_exactly`.
- **ANCHOR-12:** When a session opens with the label of a session that ended within the resume window, the Ledger MUST restore that session's served lines, dropping every entry for a file whose current file token differs from the persisted one.
  Check: the property test `resumed_ledgers_match_disk`.

## Non-goals

- Editing lines a session was never served.
- Anchors that other tools can compare; prefixes are keyed per repository.

## Related decisions

- [line-anchors](../decisions/line-anchors.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/anchors.md).
- 2026-12-22: the property Checks name their planned property tests instead of design property numbers, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/anchors.md).
- 2026-12-23: ANCHOR-11 and ANCHOR-12 split out of ANCHOR-1 and ANCHOR-10; ANCHOR-5 gives its window a default; and ANCHOR-9 uses the same window, because each requirement should hold one testable behaviour (#227); [the old text](https://github.com/vixygrey/hexward-mcp/blob/03901baf40b7f299c5e03a2c154c1f8a2f1322b8/docs/requirements/anchors.md).
