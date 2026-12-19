---
status: accepted
date: 2026-12-10
area: logbook
scope: repo
---

# Logbook

The logbook is an append-only, hash-chained operational record in its own database, with its head recorded outside the repository and an evidence export for provenance tools, over a compliance record anchored in git.
Rebuilding the index never costs it, and removed entries are caught up to the last recorded head.
The cost is that it is tamper-evident, not tamper-proof.

## Decision

- The logbook is `.hexward/logbook.db`; index rebuilds, migrations, and `hexward doctor --fix` never delete it.
- Entries record change sets, rule results, approvals, verification, served-content summaries, and hook decisions, never source text or secret values, with keyed hashes and each changed path's git blob ids.
- After every append, the daemon records the chain head outside the repository. `hexward logbook anchor` prints it, and `hexward logbook verify` checks the chain against every recorded head it finds.
- `hexward evidence export` writes selected entries as versioned JSON Lines, with sequence numbers and chain hashes.
- Hexward adds no commit trailers, notes, receipts, pull-request checks, or compliance claims.

## Options considered

- **Its own store, with heads outside (chosen):** survives index rebuilds and reveals truncation.
- **In the index store:** clearing a broken index destroys it, and a truncated chain looks valid.
- **A compliance record anchored in commits:** duplicates what [Malefica](malefica-boundary.md) does.

## Consequences

- Logbook appends follow the [apply journal](undo.md)'s commit, which completes any missing after a crash.

## History

- 2026-12-10: decided as ADR-0012, superseded by ADR-0016; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0012-hash-chained-logbook.md).
- 2026-12-11: decided as ADR-0016, superseded by ADR-0027; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0016-operational-logbook-and-evidence-export.md).
- 2026-12-11: decided as ADR-0027; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0027-logbook-store-and-anchors.md).
- 2026-12-19: moved from ADR-0012, ADR-0016 and ADR-0027 to this topic file (#214).
