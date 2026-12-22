---
area: onboarding
paths: [crates/hexward-cli/**]
anchored: false
---

# Onboarding and health

## Purpose

As a Developer, I want setup to end with something working and problems explained with fixes, so that I'm never stuck.

**Capabilities:** F15

**Milestone:** M0

## Requirements

- **ONBOARD-1:** When the Developer runs `hexward init`, the Onboarding MUST create `.hexward/`, add it to `.gitignore`, write a commented `hexward.toml` containing only settings the project needs and, from M1, one example rule, index the repository, and finish with a sight card.
  Check: review of tasks 8.4 and 10.2.
- **ONBOARD-2:** When `hexward init` runs again, the Onboarding MUST leave existing configuration unchanged and report what it skipped.
  Check: review of task 8.4.
- **ONBOARD-3:** When the Developer runs `hexward status`, the Daemon MUST report index freshness, connected sessions, and items needing attention, and from M1 also host hook status, loaded rules, and the last undo point.
  Check: review of tasks 8.5 and 14.2.
- **ONBOARD-4:** When the Developer runs `hexward doctor`, the Doctor MUST check the daemon, IPC endpoint, lock, store, grammars, configuration, git, and from M1 hooks, and report each problem with its cause and an exact fix.
  Check: review of tasks 8.6 and 14.2.
- **ONBOARD-5:** When the Developer runs `hexward doctor --fix`, the Doctor MUST apply only the fixes marked safe and report each one.
  Check: review of task 8.6.
- **ONBOARD-6:** When `hexward init` writes configuration (M1), the Onboarding MUST record the Developer's trust in the commands it declares (VERIFY-9).
  Check: review of task 11.4.

## Non-goals

- Installing Hexward itself.
- Fixes that `hexward doctor --fix` hasn't marked safe.

## Related decisions

- [config](../decisions/config.md)
- [project-trust](../decisions/project-trust.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/onboarding.md).
