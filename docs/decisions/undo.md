---
status: accepted
date: 2026-12-10
area: editing
scope: repo
---

# Undo and recovery

Every change set writes an apply journal entry first, so a crash leaves it fully applied or fully rolled back, and the same entries are the undo points, over SQLite savepoints.
Undo restores files and re-indexes them, and never overwrites the developer's later work.
The cost is a few extra flushes to disk per change set.

## Decision

- Apply writes and flushes a journal entry with each path's original content and intended hash, marked `applying`; writes and flushes temporary files; renames them into place; then commits the index, ledger, and journal in one transaction and appends the logbook.
- On start, the daemon restores paths of `applying` entries that hold the intended content, leaves the original alone, and reports anything else for the developer.
- A committed entry with missing logbook entries gets them appended.
- `undo` restores the latest or nth undo point and re-indexes. If a file changed since, the developer chooses to keep their version, undo anyway, or cancel.
- Entries live in `.hexward/journal/`, pruned to 50 undo points or 7 days by default. The journal exists from M0; undo points arrive in M1.

## Options considered

- **A file journal (chosen):** exact for files, and the index is re-derived.
- **SQLite savepoints:** can't outlive a transaction.

## Consequences

- A file someone changed after a crash is never overwritten.

## History

- 2026-12-10: decided as ADR-0009; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0009-undo-journal.md).
- 2026-12-11: decided as ADR-0026; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0026-apply-journal-recovery.md).
- 2026-12-19: moved from ADR-0009 and ADR-0026 to this topic file (#214).
