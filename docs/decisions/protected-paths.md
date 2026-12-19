---
status: accepted
date: 2026-12-11
area: safety
scope: repo
---

# Protected paths

Hexward's configuration, its policy packs, the host hook settings it writes, `.hexward/`, and `.git/` are protected, over treating them as ordinary files.
An agent working through Hexward or native tools can't weaken its own rules without the developer's approval.
The cost is a notice whenever developers edit their own configuration.

## Decision

- A change set touching `hexward.toml`, a pack file it loads, or a host configuration file written by `hexward init --host` always needs approval, and configuration can't lower that.
- A change set touching `.hexward/` or `.git/` is rejected.
- The hook denies native writes to every protected path.
- When a safety-relevant value changes any other way, the daemon tells the developer and records it in the logbook.

## Options considered

- **Protected paths (chosen):** the agent can't delete a rule and then do what it forbade.
- **Ordinary tracked files:** with live reload, an agent could remove a `block` rule or the hook itself.

## Consequences

- An agent with an unsandboxed shell can still rewrite them; the notice makes it visible, and the host's sandbox is the boundary.

## History

- 2026-12-11: decided as ADR-0021; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0021-protected-paths.md).
- 2026-12-19: moved from ADR-0021 to this topic file (#214).
