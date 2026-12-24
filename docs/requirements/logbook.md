---
area: logbook
paths: [crates/hexward-logbook/src/logbook.rs, crates/hexward-logbook/src/logbook/**]
anchored: true
---

# Logbook

## Purpose

As a Developer, I want a trustworthy record of what the agent did.

**Capabilities:** F25

**Milestone:** M2

## Requirements

- **LOG-1:** The Logbook MUST append exactly one entry for each applied change set (an undo's change set is logged only as its undo), undo, rule violation, approval request, approval decision, verification command run, hook decision, and session start and end ([logbook](../decisions/logbook.md)).
  Check: the property test `the_logbook_is_complete_and_tamper_evident`.
- **LOG-2:** The logbook entries MUST each include a timestamp, session, kind, structured details, and the hash of the previous entry.
  Check: the property test `the_logbook_is_complete_and_tamper_evident`.
- **LOG-3:** The Logbook MUST record served-content summaries per session (paths, byte counts, tokens issued, withheld files) and MUST NOT record source text or secret values.
  Check: the property test `the_logbook_is_complete_and_tamper_evident`.
- **LOG-4:** When the Developer runs `hexward logbook verify`, the Logbook MUST recompute the chain, report the first entry where it breaks, and report a chain that is shorter than or disagrees with any recorded head (LOG-7).
  Check: the property test `the_logbook_is_complete_and_tamper_evident`.
- **LOG-5:** When the Developer runs `hexward logbook` (aliases `grimoire` and `audit`) with filters, the Logbook MUST list matching entries.
  Check: review of task 18.2.
- **LOG-6:** The Logbook MUST be stored in its own database, `.hexward/logbook.db`, which index rebuilds, store migrations, and `hexward doctor --fix` never delete ([logbook](../decisions/logbook.md)).
  Check: review of task 18.6.
- **LOG-7:** When the Logbook appends an entry, the Logbook MUST record the chain head (sequence and hash) in the user state directory.
  Check: the property test `the_logbook_is_complete_and_tamper_evident`.
- **LOG-8:** The Logbook MUST store keyed hashes (ANCHOR-8), plus the git blob ids of changed paths that the evidence export carries, and never plain content hashes.
  Check: the property test `the_logbook_is_complete_and_tamper_evident`.
- **LOG-9:** When the Developer runs `hexward logbook anchor`, the Logbook MUST print the recorded chain head.
  Check: review of task 18.6.
- **LOG-10:** When the Developer runs `hexward logbook` with `--export`, the Logbook MUST write the matching entries as JSON Lines.
  Check: review of task 18.2.

## Non-goals

- Tamper-proofing; the chain is tamper-evident up to the last recorded head.
- Compliance claims, receipts, or commit trailers.

## Related decisions

- [logbook](../decisions/logbook.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, and LOG-2 opens in the EARS form, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/logbook.md).
- 2026-12-22: LOG-1 appends exactly one entry for each event, and the property Checks name their planned tests, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/logbook.md).
- 2026-12-23: LOG-9 split out of LOG-7, and LOG-10 out of LOG-5, because each requirement should hold one testable behaviour (#227); [the old text](https://github.com/vixygrey/hexward-mcp/blob/03901baf40b7f299c5e03a2c154c1f8a2f1322b8/docs/requirements/logbook.md).
