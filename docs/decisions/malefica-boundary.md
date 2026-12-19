---
status: accepted
date: 2026-12-10
area: integration
scope: repo
---

# Malefica boundary

Hexward helps agents read and change code correctly, Malefica proves what happened, and they meet only at the evidence export, hook coexistence, and pre-apply checks, over a code dependency.
Malefica's edit check runs on edits made through Hexward, on every host.
The cost is starting each declared check before every change set.

## Decision

- Hexward makes no receipts, commit trailers, pull-request checks, or compliance claims; Malefica indexes and edits nothing.
- Hexward's verification is feedback for the agent; Malefica's is evidence.
- Each tool installs only its own hook entries; Hexward's go first, and where decisions combine, deny beats ask and ask beats allow.
- A project may declare `[[pre_apply]]` checks: trusted commands that receive the change set's resolved paths, without content, and reject it on any failure, before approval.
- The export and pre-apply input schemas are versioned contracts, changed with Malefica.
- Neither project links or requires the other.

## Options considered

- **Pre-apply checks (chosen):** general, and work on every host.
- **A paths field in every `edit` call:** only hosts with hooks on MCP tools, and costs tokens.
- **A Malefica-specific integration:** a code dependency.

## Consequences

- A failing or untrusted check blocks changes until fixed or trusted.

## History

- 2026-12-10: decided as ADR-0015, superseded by ADR-0017; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0015-truenorth-separation.md).
- 2026-12-11: decided as ADR-0017, superseded by ADR-0034; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0017-compass-and-truenorth-boundary.md).
- 2026-12-18: decided as ADR-0034; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0034-malefica-boundary-and-pre-apply-checks.md).
- 2026-12-19: moved from ADR-0015, ADR-0017 and ADR-0034 to this topic file (#214).
