---
status: accepted
date: 2026-12-10
area: enforcement
scope: repo
---

# Native writes

`hexward hook` answers the host's pre-tool hook, and by default denies every native write inside the repository and fails closed on private reads, over leaving native tools unchecked.
On hosts with pre-tool hooks, no prompt routes around Hexward's rules.
The cost is that shell commands stay best-effort, and the host's sandbox is the real boundary for them.

## Decision

- The hook replies in the host's format with allow, deny with a message, or ask.
- Native edits, creates, deletes, and moves inside the repository are denied with a pointer to Hexward's `edit` tool; `hooks.native_edits` can set `ask` or `allow`.
- Native writes to opaque files are allowed, but path rules and [protected paths](protected-paths.md) still apply.
- When the daemon can't answer within the hook timeout, the hook decides from configuration: it denies reads of `privacy.local` paths and writes to protected paths, applies the write fallback (`deny` by default), and allows other reads.
- The daemon answers hooks once configuration loads, before its startup scan.
- `hexward init --host` writes the host's configuration; support is full, partial, or advisory by host.

## Options considered

- **Deny every native write (chosen):** a new file can't dodge the rules.
- **Deny edits to tracked files only:** a file created natively bypassed every rule.
- **Advisory tools only:** a prompt could route around every guarantee.

## Consequences

- Local-only files stay private while the daemon is down.

## History

- 2026-12-10: decided as ADR-0007, superseded by ADR-0025; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0007-enforcement-through-host-hooks.md).
- 2026-12-11: decided as ADR-0025; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0025-native-write-policy.md).
- 2026-12-19: moved from ADR-0007 and ADR-0025 to this topic file (#214).
