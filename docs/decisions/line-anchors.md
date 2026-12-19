---
status: accepted
date: 2026-12-10
area: editing
scope: repo
---

# Line anchors

Every served line carries a `LINE:PREFIX` anchor from a keyed BLAKE3 hash, and an edit resolves only against lines its session was served, over identifying lines by content alone.
Duplicate lines stay addressable, and a served hash can't confirm a guess about a file without the repository's key.
The cost is hashes no other tool can compare.

## Decision

- An anchor is `LINE:PREFIX`, such as `142:a3f9`: the number locates the line and the hash prefix, 4 to 16 hex characters, validates it.
- Every hash Hexward serves or logs is keyed with 32 random bytes per repository, kept in the user state directory and never served; the evidence export's git blob ids are the one exception.
- The ledger keeps each served line's full hash and number per session; a line never served can't be edited.
- Before an edit, a contiguous run of target lines relocates by one offset only if exactly one offset in the window (±20 lines) matches every line; otherwise the edit is stale.
- After an edit, served lines are remapped from the diff, so later anchors stay valid without a re-read.

## Options considered

- **Keyed anchors that relocate as ranges (chosen):** safe for secrets, and multi-line edits never land on shuffled lines.
- **Plain-hash anchors:** anyone holding a transcript could confirm guesses about a short secret.
- **Content hash alone:** identical lines, such as closing braces, could never be targeted.

## Consequences

- The key protects transcripts, logs, and exports; an agent that can read it could read the secrets directly anyway.

## History

- 2026-12-10: decided as ADR-0002, superseded by ADR-0023; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0002-line-hash-anchors.md).
- 2026-12-11: decided as ADR-0023; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0023-keyed-line-anchors.md).
- 2026-12-19: moved from ADR-0002 and ADR-0023 to this topic file (#214).
