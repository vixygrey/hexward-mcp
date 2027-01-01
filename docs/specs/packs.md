---
spec: packs
paths: [crates/hexward-rules/**]
anchored: false
---

# Policy packs

## Purpose

As a team lead, I want to share a standard set of rules across projects.

**Capabilities:** F34

**Milestone:** M5

## Requirements

- **PACK-1:** The Pack_Manager MUST load packs listed in `extends` in `hexward.toml`, by built-in name, installed name, or relative path, in the order listed, with project rules applied last.
  Test: `configuration_precedence_per_key`
- **PACK-2:** The packs MUST each declare a name, version, description, and rules.
  Check: inspection, in the review of #164.
- **PACK-3:** The Hexward binary MUST ship starter packs for secret hygiene, Rust safety, and logging of sensitive fields, each labelled as heuristic and not a compliance certification.
  Check: inspection, in the review of #165.
- **PACK-4:** When the Developer runs `hexward pack add <path or git URL>`, the Pack_Manager MUST fetch a git URL with the system `git` command, show the pack's rules, and install it into the user packs directory after confirmation.
  Check: inspection, in the review of #166.
- **PACK-5:** When two packs define the same rule id, the Pack_Manager MUST use the later one and report the override in `hexward config explain`.
  Test: `configuration_precedence_per_key`

## Non-goals

- Compliance certification; starter packs are heuristic.
- A pack registry or hosted service.

## Related decisions

- [config](../decisions/config.md)
- [project-trust](../decisions/project-trust.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, and PACK-2 opens in the EARS form, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/packs.md).
- 2026-12-22: the property Checks name their planned property tests instead of design property numbers, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/packs.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/packs.md).
