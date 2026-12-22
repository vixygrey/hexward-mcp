---
area: daemon
paths: [crates/hexward-daemon/**]
anchored: false
---

# Daemon and sessions

## Purpose

As a Developer, I want one Hexward process per repository shared by every agent and tool, so that all of them see the same state.

**Capabilities:** F01

**Milestone:** M0

## Requirements

- **DAEMON-1:** THE Daemon MUST own all state for exactly one repository, guaranteed by a lock file in `.hexward/`.
  Check: the test for Property 19.
- **DAEMON-2:** WHEN a client starts and no Daemon is running for its repository, THE client MUST start one and connect to it.
  Check: the test for Property 19.
- **DAEMON-3:** WHEN a second Daemon starts for a repository whose lock is held by a live process, THE second Daemon MUST exit and name the holding process.
  Check: the test for Property 19.
- **DAEMON-4:** IF the process recorded in the lock is no longer running, THEN THE Daemon MUST treat the lock as stale and take it.
  Check: the test for Property 19.
- **DAEMON-5:** THE Daemon MUST accept clients over a local IPC endpoint readable and writable only by the current user.
  Check: review of task 2.2.
- **DAEMON-6:** THE Session_Manager MUST create one session per client connection, with its own ledger and an optional label shown in user-facing output, and MUST let components from later milestones attach their own per-session state.
  Check: review of task 2.3.
- **DAEMON-7:** WHEN no client has been connected for the configured idle period (default 10 minutes), THE Daemon MUST checkpoint the store and exit.
  Check: review of task 2.2.
- **DAEMON-8:** WHEN a session ends, THE Session_Manager MUST notify every component that attached per-session state, so that each releases it (for example the token vault in SECRET-10 and leases in LEASE-6).
  Check: review of task 2.3.
- **DAEMON-9:** IF a client opens a session with a label that a live session holds, THEN THE Session_Manager MUST reject it with a typed error naming the label.
  Check: the test for Property 51.
- **DAEMON-10:** THE Daemon MUST take the repository root to be the nearest ancestor directory containing `hexward.toml`, otherwise the root of the git work tree (including a linked worktree, whose `.git` is a file), otherwise the directory where `hexward init` runs; nested work trees such as submodules are separate repositories and are excluded from their parent.
  Check: review of task 2.2.
- **DAEMON-11:** WHEN a client finds a running Daemon from a different build, THE client MUST connect if their protocol versions are compatible, ask the Daemon to restart from the client's build once no session is connected, and otherwise fail with a typed error naming both versions.
  Check: review of task 2.2.

## Non-goals

- Sharing one Daemon between repositories; each repository, linked worktree, and submodule gets its own.
- Clients on other machines or other user accounts; the endpoint is local to one user.

## Related decisions

- [daemon](../decisions/daemon.md)

## History

- 2026-12-19: first recorded (#214).
