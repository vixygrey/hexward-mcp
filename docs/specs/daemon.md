---
spec: daemon
paths: [crates/hexward-daemon/**]
anchored: false
---

# Daemon and sessions

## Purpose

As a Developer, I want one Hexward process per repository shared by every agent and tool, so that all of them see the same state.

**Capabilities:** F01

**Milestone:** M0

## Requirements

- **DAEMON-1:** The Daemon MUST own all state for exactly one repository, guaranteed by a lock file in `.hexward/`.
  Test: `one_daemon_per_repository`
- **DAEMON-2:** When a client starts and no Daemon is running for its repository, the client MUST start one and connect to it.
  Test: `one_daemon_per_repository`
- **DAEMON-3:** When a second Daemon starts for a repository whose lock is held by a live process, the second Daemon MUST exit and name the holding process.
  Test: `one_daemon_per_repository`
- **DAEMON-4:** If the process recorded in the lock is no longer running, the Daemon MUST treat the lock as stale and take it.
  Test: `one_daemon_per_repository`
- **DAEMON-5:** The Daemon MUST accept clients over a local IPC endpoint readable and writable only by the current user.
  Check: inspection, in the review of #37.
- **DAEMON-6:** The Session_Manager MUST create one session per client connection the Daemon accepts, with its own ledger and an optional label shown in user-facing output, and MUST let components from later milestones attach their own per-session state.
  Check: inspection, in the review of #38.
- **DAEMON-7:** When no accepted client has been connected for the configured idle period (default 10 minutes), the Daemon MUST checkpoint the store and exit.
  Check: inspection, in the review of #37.
- **DAEMON-8:** When a session ends, the Session_Manager MUST notify every component that attached per-session state, so that each releases it (for example the token vault in SECRET-10 and leases in LEASE-6).
  Check: inspection, in the review of #38.
- **DAEMON-9:** If a client opens a session with a label that a live session holds, the Session_Manager MUST reject it with a typed error naming the label.
  Test: `resumed_ledgers_match_disk`
- **DAEMON-10:** The Daemon MUST take the repository root to be the nearest ancestor directory containing `hexward.toml`, otherwise the root of the git work tree (including a linked worktree, whose `.git` is a file), otherwise the directory where `hexward init` runs; nested work trees such as submodules are separate repositories and are excluded from their parent.
  Check: inspection, in the review of #37.
- **DAEMON-11:** When a client finds a running Daemon from a different build, the client MUST connect if their protocol versions are compatible, ask the Daemon to restart from the client's build once no session is connected, and otherwise fail with a typed error naming both versions.
  Check: inspection, in the review of #37.
- **DAEMON-12:** If the user a connecting client runs as, which the operating system reports as the socket peer's effective user ID on Linux and the pipe client's token user SID on Windows (PKG-5), differs from the Daemon process's own, the Daemon MUST close the connection without reading or sending any bytes and without creating a session ([daemon](../decisions/daemon.md)).
  Test: `clients_of_other_users_are_refused`
- **DAEMON-13:** If the operating system can't report a connecting client's user, the Daemon MUST close the connection without reading or sending any bytes and without creating a session ([daemon](../decisions/daemon.md)).
  Test: `clients_of_other_users_are_refused`

## Non-goals

- Sharing one Daemon between repositories; each repository, linked worktree, and submodule gets its own.
- Clients on other machines or other user accounts; the endpoint is local to one user.

## Related decisions

- [daemon](../decisions/daemon.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/daemon.md).
- 2026-12-22: the property Checks name their planned property tests instead of design property numbers, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/daemon.md).
- 2026-12-27: DAEMON-12 and DAEMON-13 refuse clients of other users, and clients whose user can't be read, because THREAT-18's ward named a peer credential check that no requirement asked for; DAEMON-6 and DAEMON-7 count only accepted clients (#239); [the old text](https://github.com/vixygrey/hexward-mcp/blob/2a55297def80865e65f6ad571b0969c1e2fe9a1a/docs/requirements/daemon.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/daemon.md).
