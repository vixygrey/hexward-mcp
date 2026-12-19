---
status: accepted
date: 2026-12-10
area: scope
scope: repo
---

# Library and MCP server

Hexward is a Rust library with an MCP server, a CLI, and host hook adapters, over a complete agent harness of its own.
The host keeps the agent loop, model, and sandbox; Hexward adds grounding, safe editing, rules, privacy, and a record of what happened.
The cost is depending on each host to route its native tools through Hexward.

## Decision

- Hexward provides grounding, anchored editing, deterministic rules, privacy controls, and a logbook, to every host that speaks MCP.
- The host keeps the agent loop, the model, the conversation, the sandbox, memory, and skills.
- Rust agents can embed the library directly, with the same guarantees and no MCP.
- The MCP server is built on the official Rust SDK, `rmcp`.

## Options considered

- **Library and MCP server (chosen):** useful from the first milestone, inside tools developers already use.
- **A complete agent harness:** the first design, 78 capabilities over nine milestones, years of work for a small team, and the established harnesses already cover the loop.

## Consequences

- Enforcement depends on the host routing its native tools through Hexward ([native-writes](native-writes.md)).
- Hexward can't control what the host sends its model; privacy controls cover what Hexward serves.

## History

- 2026-12-10: decided as ADR-0001; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0001-library-and-mcp-server.md).
- 2026-12-19: moved from ADR-0001 to this topic file (#214).
