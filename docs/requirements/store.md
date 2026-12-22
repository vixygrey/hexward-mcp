---
area: store
paths: [crates/hexward-store/**]
anchored: false
---

# Store and concurrency

## Purpose

As a Developer, I want Hexward's state stored safely while many clients use it at once, so that it never corrupts or deadlocks.

**Capabilities:** F01

**Milestone:** M0

## Requirements

- **STORE-1:** The Store MUST keep all structured per-repository state except the logbook (LOG-6) in `.hexward/state.db`, an SQLite database in WAL mode accessed with `rusqlite`.
  Check: review of task 1.2.
- **STORE-2:** The Writer_Task MUST perform every write, applying requests in submission order.
  Check: the test for Property 18.
- **STORE-3:** The Read_Pool MUST serve reads through read-only connections that run concurrently with the Writer_Task.
  Check: review of task 1.2.
- **STORE-4:** The Daemon MUST run blocking SQLite calls off the async runtime.
  Check: review of task 1.2.
- **STORE-5:** The Store MUST apply versioned migrations through the Writer_Task, each in one transaction.
  Check: the test for Property 18.
- **STORE-6:** If a migration fails, the Store MUST roll it back and remain at the previous version.
  Check: the test for Property 18.
- **STORE-7:** If the store's schema version is newer than the running binary supports, the Daemon MUST refuse to start and report both versions.
  Check: review of task 1.3.

## Non-goals

- Keeping the logbook in the store; it has its own database (LOG-6).
- A database server, or a store shared between repositories.

## Related decisions

- [daemon](../decisions/daemon.md)
- [logbook](../decisions/logbook.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/store.md).
