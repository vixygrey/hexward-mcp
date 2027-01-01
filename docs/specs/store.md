---
spec: store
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
  Check: inspection, in the review of #26.
- **STORE-2:** The Writer_Task MUST perform every write, applying requests in submission order.
  Test: `writer_order_and_migration_atomicity`
- **STORE-3:** The Read_Pool MUST serve reads through read-only connections that run concurrently with the Writer_Task.
  Check: inspection, in the review of #26.
- **STORE-4:** The Daemon MUST run blocking SQLite calls off the async runtime.
  Check: inspection, in the review of #26.
- **STORE-5:** The Store MUST apply versioned migrations through the Writer_Task, each in one transaction.
  Test: `writer_order_and_migration_atomicity`
- **STORE-6:** If a migration fails, the Store MUST roll it back and remain at the previous version.
  Test: `writer_order_and_migration_atomicity`
- **STORE-7:** If the store's schema version is newer than the running binary supports, the Daemon MUST refuse to start and report both versions.
  Check: inspection, in the review of #28.

## Non-goals

- Keeping the logbook in the store; it has its own database (LOG-6).
- A database server, or a store shared between repositories.

## Related decisions

- [daemon](../decisions/daemon.md)
- [logbook](../decisions/logbook.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/store.md).
- 2026-12-22: the property Checks name their planned property tests instead of design property numbers, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/store.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/store.md).
