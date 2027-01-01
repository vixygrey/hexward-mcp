---
spec: library
paths: [crates/hexward/**]
anchored: false
---

# Library API

## Purpose

As a Rust developer building my own agent, I want the same guarantees as a library, so that I don't need MCP.

**Capabilities:** F01, F02

**Milestone:** M0

## Requirements

- **LIB-1:** The Library MUST expose every tool operation as a typed async Rust API.
  Test: `library_modes_agree`
- **LIB-2:** The Library MUST offer client mode, which connects to the Daemon, and embedded mode, which runs the engine in-process and takes the repository lock.
  Check: inspection, in the review of #82.
- **LIB-3:** If embedded mode starts while a Daemon holds the lock, the Library MUST fail with a typed error suggesting client mode.
  Check: inspection, in the review of #82.
- **LIB-4:** The Library MUST return the same results in both modes.
  Test: `library_modes_agree`

## Non-goals

- Bindings for languages other than Rust; other agents use the MCP server.

## Related decisions

- [library-and-mcp-server](../decisions/library-and-mcp-server.md)
- [daemon](../decisions/daemon.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/library.md).
- 2026-12-22: the property Checks name their planned property tests instead of design property numbers, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/library.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/library.md).
