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

- **ONBOARD-1:** WHEN the Developer runs `hexward init`, THE Onboarding MUST create `.hexward/`, add it to `.gitignore`, write a commented `hexward.toml` containing only settings the project needs and, from M1, one example rule, index the repository, and finish with a sight card.
  Check: review of tasks 8.4 and 10.2.
- **ONBOARD-2:** WHEN `hexward init` runs again, THE Onboarding MUST leave existing configuration unchanged and report what it skipped.
  Check: review of task 8.4.
- **ONBOARD-3:** WHEN the Developer runs `hexward status`, THE Daemon MUST report index freshness, connected sessions, and items needing attention, and from M1 also host hook status, loaded rules, and the last undo point.
  Check: review of tasks 8.5 and 14.2.
- **ONBOARD-4:** WHEN the Developer runs `hexward doctor`, THE Doctor MUST check the daemon, IPC endpoint, lock, store, grammars, configuration, git, and from M1 hooks, and report each problem with its cause and an exact fix.
  Check: review of tasks 8.6 and 14.2.
- **ONBOARD-5:** WHEN the Developer runs `hexward doctor --fix`, THE Doctor MUST apply only the fixes marked safe and report each one.
  Check: review of task 8.6.
- **ONBOARD-6:** WHEN `hexward init` writes configuration (M1), THE Onboarding MUST record the Developer's trust in the commands it declares (VERIFY-9).
  Check: review of task 11.4.

## Non-goals

- Installing Hexward itself.
- Fixes that `hexward doctor --fix` hasn't marked safe.

## Related decisions

- [config](../decisions/config.md)
- [project-trust](../decisions/project-trust.md)

## History

- 2026-12-19: first recorded (#214).
