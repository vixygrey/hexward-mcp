---
spec: onboarding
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
  Check: inspection, in the review of #88 and #100.
- **ONBOARD-2:** When `hexward init` runs again, the Onboarding MUST leave existing configuration unchanged and report what it skipped.
  Check: inspection, in the review of #88.
- **ONBOARD-3:** When the Developer runs `hexward status`, the Daemon MUST report index freshness, connected sessions, and items needing attention, and from M1 also host hook status, loaded rules, and the last undo point.
  Check: inspection, in the review of #89 and #118.
- **ONBOARD-4:** When the Developer runs `hexward doctor`, the Doctor MUST check the daemon, IPC endpoint, lock, store, grammars, configuration, git, and from M1 hooks, and report each problem with its cause and an exact fix.
  Check: inspection, in the review of #90 and #118.
- **ONBOARD-5:** When the Developer runs `hexward doctor --fix`, the Doctor MUST apply only the fixes marked safe and report each one.
  Check: inspection, in the review of #90.
- **ONBOARD-6:** When `hexward init` writes configuration (M1), the Onboarding MUST record the Developer's trust in the commands it declares (VERIFY-9).
  Check: inspection, in the review of #106.

## Non-goals

- Installing Hexward itself.
- Fixes that `hexward doctor --fix` hasn't marked safe.

## Related decisions

- [config](../decisions/config.md)
- [project-trust](../decisions/project-trust.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/onboarding.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/onboarding.md).
