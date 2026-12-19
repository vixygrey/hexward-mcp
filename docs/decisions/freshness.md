---
status: accepted
date: 2026-12-10
area: index
scope: repo
---

# Freshness

Hexward checks each file's size and modification time before returning anything about it, hashes racy files on every check, and re-indexes changed files inline, over trusting the index.
A result reflects each file as it was when Hexward read it.
The cost is a `stat` per file in a result, and a hash per check while a recent change settles.

## Decision

- On start, the daemon compares stored sizes and modification times, hashes only files that differ, and re-parses only changed ones.
- File and git events trigger scoped re-validation; after a checkout, pull, merge, or rebase, the files git reports, falling back to a full stat scan.
- A file whose stored time isn't older than its check by the timestamp granularity is racy, and is hashed on every check until it settles, as git does.
- Served lines and file tokens are hashed from the exact bytes served.
- A query waits, up to a timeout, for files a scan hasn't reached. Configured paths are always hashed.
- When a file changes outside Hexward, its served lines are dropped and the session is told.

## Options considered

- **Checks with racy hashing (chosen):** catches same-size rewrites within one timestamp tick.
- **Size and time alone:** misses those rewrites, and claimed a result is never stale, which no check can promise.

## Consequences

- A change after the read is caught at the next read, by the file-changed notice, or by the stale check on edit.

## History

- 2026-12-10: decided as ADR-0005, superseded by ADR-0028; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0005-verify-on-read.md).
- 2026-12-11: decided as ADR-0028; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0028-racy-freshness.md).
- 2026-12-19: moved from ADR-0005 and ADR-0028 to this topic file (#214).
