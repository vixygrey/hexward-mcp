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

- **STORE-1:** THE Store MUST keep all structured per-repository state except the logbook (LOG-6) in `.hexward/state.db`, an SQLite database in WAL mode accessed with `rusqlite`.
  Check: review of task 1.2.
- **STORE-2:** THE Writer_Task MUST perform every write, applying requests in submission order.
  Check: the test for Property 18.
- **STORE-3:** THE Read_Pool MUST serve reads through read-only connections that run concurrently with the Writer_Task.
  Check: review of task 1.2.
- **STORE-4:** THE Daemon MUST run blocking SQLite calls off the async runtime.
  Check: review of task 1.2.
- **STORE-5:** THE Store MUST apply versioned migrations through the Writer_Task, each in one transaction.
  Check: the test for Property 18.
- **STORE-6:** IF a migration fails, THEN THE Store MUST roll it back and remain at the previous version.
  Check: the test for Property 18.
- **STORE-7:** IF the store's schema version is newer than the running binary supports, THEN THE Daemon MUST refuse to start and report both versions.
  Check: review of task 1.3.

## Non-goals

- Keeping the logbook in the store; it has its own database (LOG-6).
- A database server, or a store shared between repositories.

## Related decisions

- [daemon](../decisions/daemon.md)
- [logbook](../decisions/logbook.md)

## History

- 2026-12-19: first recorded (#214).
