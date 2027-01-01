---
spec: packaging
paths: [Cargo.toml, .github/workflows/**]
anchored: false
---

# Packaging

## Purpose

As a Developer in any language, I want one binary with nothing else to install, so that setup takes a minute.

**Capabilities:** F15, F36

**Milestone:** all

## Requirements

- **PKG-1:** The Hexward binary MUST provide the daemon, MCP adapter, hook adapters, CLI, and watch view as subcommands of one executable.
  Check: inspection, in the review of #18.
- **PKG-2:** The Hexward binary MUST run with no runtime dependency beyond the operating system, reading git data directly with `gitoxide`; only `hexward pack add` from a git URL uses the system `git` command.
  Check: inspection, in the review of #96.
- **PKG-3:** The Hexward binary MUST require a C toolchain only at build time.
  Check: inspection, in the review of #96.
- **PKG-4:** The Hexward binary MUST NOT contain a model client, inference code, or network client ([no-model-calls](../decisions/no-model-calls.md)).
  Check: inspection, in the review of #96.
- **PKG-5:** The Hexward binary MUST build for Linux from M0 and for Windows from M5.
  Check: inspection, in the review of #18 and #172.
- **PKG-6:** The Hexward binary MUST NOT link Malefica ([malefica-boundary](../decisions/malefica-boundary.md)).
  Check: inspection, in the review of #96.

## Non-goals

- Any hosted service.

## Related decisions

- [no-model-calls](../decisions/no-model-calls.md)
- [tree-sitter-first](../decisions/tree-sitter-first.md)
- [malefica-boundary](../decisions/malefica-boundary.md)
- [name](../decisions/name.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/packaging.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/packaging.md).
