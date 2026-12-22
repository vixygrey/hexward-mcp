---
area: mcp-server
paths: [crates/hexward-mcp/**, crates/hexward-protocol/**]
anchored: false
---

# MCP server and result envelope

## Purpose

As a Developer, I want Hexward to appear in my agent as a set of clear tools, so that the agent uses them without special prompting.

**Capabilities:** F02, F16

**Milestone:** M0

## Requirements

- **MCP-1:** The MCP_Adapter MUST serve the MCP protocol over stdio using the `rmcp` crate and forward each tool call to the Daemon.
  Check: review of task 7.1.
- **MCP-2:** The MCP_Adapter MUST expose the tools `map`, `outline`, `read`, `find_symbol`, `refs`, `grep`, and `edit` in M0, adding `verify` and `undo` in M1, `apply_pattern`, `impact`, `review`, and `context` in M3, and `lease` and `release` in M4.
  Check: review of tasks 7.1, 11.2, 12.3, 20.1, 21.1, 22.1, 24.1, and 26.1.
- **MCP-3:** The MCP_Adapter MUST publish server instructions telling the model to use Hexward tools for tracked files, to use anchors exactly as served, and to read `hint` fields.
  Check: review of task 7.1.
- **MCP-4:** The MCP_Adapter MUST return every tool result in one envelope with a status, the payload, any notices, and an optional hint.
  Check: the test for Property 21.
- **MCP-5:** When a tool call fails, the MCP_Adapter MUST return a typed error code, the cause, and a next action in the model register.
  Check: the test for Property 21.
- **MCP-6:** The MCP_Adapter MUST publish a schema version, and MUST change tool names, fields, or error codes only with a schema version change.
  Check: review of task 2.1.
- **MCP-7:** The MCP_Adapter MUST NOT include themed wording, emoji, or decoration in any model-facing text.
  Check: the test for Property 22.

## Non-goals

- Transports other than stdio for the MCP server.
- Steering the model beyond the server instructions and the `hint` field.

## Related decisions

- [library-and-mcp-server](../decisions/library-and-mcp-server.md)
- [identity](../decisions/identity.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/mcp-server.md).
