---
spec: mcp-server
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
  Check: inspection, in the review of #80.
- **MCP-2:** The MCP_Adapter MUST expose the tools `map`, `outline`, `read`, `find_symbol`, `refs`, `grep`, and `edit` in M0, adding `verify` and `undo` in M1, `apply_pattern`, `impact`, `review`, and `context` in M3, and `lease` and `release` in M4.
  Check: inspection, in the review of #80, #104, #110, #142, #144, #147, #151, and #155.
- **MCP-3:** The MCP_Adapter MUST publish server instructions telling the model to use Hexward tools for tracked files, to use anchors exactly as served, and to read `hint` fields.
  Check: inspection, in the review of #80.
- **MCP-4:** The MCP_Adapter MUST return every tool result in one envelope with a status, the payload, any notices, and an optional hint.
  Test: `envelopes_are_always_well_formed`
- **MCP-5:** When a tool call fails, the MCP_Adapter MUST return a typed error code, the cause, and a next action in the model register.
  Test: `envelopes_are_always_well_formed`
- **MCP-6:** The MCP_Adapter MUST publish a schema version, and MUST change tool names, fields, or error codes only with a schema version change.
  Check: inspection, in the review of #36.
- **MCP-7:** The MCP_Adapter MUST NOT include themed wording, emoji, or decoration in any model-facing text.
  Test: `model_facing_text_has_no_decoration`

## Non-goals

- Transports other than stdio for the MCP server.
- Steering the model beyond the server instructions and the `hint` field.

## Related decisions

- [library-and-mcp-server](../decisions/library-and-mcp-server.md)
- [identity](../decisions/identity.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/mcp-server.md).
- 2026-12-22: the property Checks name their planned property tests instead of design property numbers, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/mcp-server.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/mcp-server.md).
