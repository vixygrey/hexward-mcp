---
status: accepted
date: 2026-12-11
area: safety
scope: repo
---

# Decision channel

Approvals and undo-conflict choices count only from channels the agent can't drive, confirmed by a code shown only to the developer, over accepting `hexward approve` from any process.
An agent can't approve its own change by running a command.
The cost is no scripted approvals; unattended runs use pre-authorized operation classes.

## Decision

- A decision is accepted only from an MCP elicitation answered in the host's interface, an interactive `hexward watch`, or `hexward approve`, `deny`, or `undo` in a terminal after the developer types the request's confirmation code.
- The code appears only on developer-facing channels, never in a model-facing result, the logbook, or events sent to non-interactive clients.
- The model-facing pending result carries the request id and an instruction to wait.
- The CLI reads the code from the controlling terminal, and refuses without one.
- A decision arriving any other way is rejected and logged.

## Options considered

- **A channel the agent can't drive (chosen):** an agent's shell can't approve for it.
- **Approval from any process, with command rules to block the agent:** command rules are best-effort, so they can't carry the guarantee.

## Consequences

- A host that gives the agent a pseudo-terminal and the developer's notifications weakens this to the host's own isolation.

## History

- 2026-12-11: decided as ADR-0020; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0020-developer-decision-channel.md).
- 2026-12-19: moved from ADR-0020 to this topic file (#214).
