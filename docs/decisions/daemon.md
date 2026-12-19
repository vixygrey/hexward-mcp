---
status: accepted
date: 2026-12-10
area: runtime
scope: repo
---

# Daemon

One daemon per repository owns the store, the single writer, every session's ledger, approvals, leases, and events, and every client reaches it over local IPC, over one server process per MCP client.
Several agents share one state without write races.
The cost is a little IPC latency per call, which the M0 benchmark measures.

## Decision

- `hexward mcp` is a thin stdio adapter that connects to the daemon, starting it if none is running; `hexward hook` and the other commands are clients too.
- A lock file in `.hexward/` allows one daemon per repository. The socket, or named pipe on Windows, lives in the platform runtime or cache directory, named by a hash of the repository path.
- The daemon exits after an idle period with no clients, 10 minutes by default.
- The library has a client mode and an embedded mode, which runs the same engine in-process and takes the lock itself.
- One writer task applies every write in order, and a pool of read-only connections serves reads, with SQLite in WAL mode.

## Options considered

- **One daemon per repository (chosen):** coordination between agents and a live view come naturally, and startup is paid once.
- **One process per MCP client:** separate ledgers and writers, so no coordination and racing writes.

## Consequences

- Leases and the watch view are possible.

## History

- 2026-12-10: decided as ADR-0004; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0004-per-repo-daemon.md).
- 2026-12-19: moved from ADR-0004 to this topic file (#214).
