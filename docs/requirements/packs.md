---
area: packs
paths: [crates/hexward-rules/**]
anchored: false
---

# Policy packs

## Purpose

As a team lead, I want to share a standard set of rules across projects.

**Capabilities:** F34

**Milestone:** M5

## Requirements

- **PACK-1:** THE Pack_Manager MUST load packs listed in `extends` in `hexward.toml`, by built-in name, installed name, or relative path, in the order listed, with project rules applied last.
  Check: the test for Property 20.
- **PACK-2:** EACH pack MUST declare a name, version, description, and rules.
  Check: review of task 30.1.
- **PACK-3:** THE Hexward binary MUST ship starter packs for secret hygiene, Rust safety, and logging of sensitive fields, each labelled as heuristic and not a compliance certification.
  Check: review of task 30.2.
- **PACK-4:** WHEN the Developer runs `hexward pack add <path or git URL>`, THE Pack_Manager MUST fetch a git URL with the system `git` command, show the pack's rules, and install it into the user packs directory after confirmation.
  Check: review of task 30.3.
- **PACK-5:** WHEN two packs define the same rule id, THE Pack_Manager MUST use the later one and report the override in `hexward config explain`.
  Check: the test for Property 20.

## Non-goals

- Compliance certification; starter packs are heuristic.
- A pack registry or hosted service.

## Related decisions

- [config](../decisions/config.md)
- [project-trust](../decisions/project-trust.md)

## History

- 2026-12-19: first recorded (#214).
