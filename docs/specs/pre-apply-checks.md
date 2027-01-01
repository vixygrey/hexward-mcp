---
spec: pre-apply-checks
paths: [crates/hexward-rules/**]
anchored: false
---

# Pre-apply checks

## Purpose

As a Developer, I want my own checks run on every change set before it is approved, so that changes they refuse never land.
These requirements say what a check is given and when its result refuses a change set.
The commands that run after apply are in [verification](verification.md).

**Capabilities:** F19

**Milestone:** M1

## Requirements

- **PRECHECK-1:** If `hexward.toml` declares pre-apply checks, each with a name, command, and timeout (default 10 seconds), the Verifier MUST run each one, in declaration order, in the Pipeline's pre-apply check step ([gate-pipeline](gate-pipeline.md)) of every change set, whatever its source, in the repository root with the Developer's environment ([malefica-boundary](../decisions/malefica-boundary.md)).
  Check: inspection, in the review of #258.
- **PRECHECK-2:** The Verifier MUST give each pre-apply check, on standard input, one JSON document matching the versioned JSON Schema published as `docs/schemas/pre-apply-v<N>.json`, containing the session label, the source of the change set (`edit`, `undo`, or, from M3, `codemod`), and every repository-relative path the change set touches after the resolve step, each with its kind of change (`modify`, `create`, `delete`, or `move`, listed once under its new path with its source path), and no file content.
  Test: `pre_apply_checks_see_every_path_and_refuse_before_apply`
- **PRECHECK-3:** If a pre-apply check exits with a status other than zero, is terminated by a signal, exceeds its timeout, cannot be started, or is not trusted under [VERIFY-9 and VERIFY-10](verification.md), the Pipeline MUST reject the change set before the approval step, with the check's name and either its combined standard output and error, trimmed as [VERIFY-3](verification.md) trims, or, when it never started, the reason.
  Test: `pre_apply_checks_see_every_path_and_refuse_before_apply`
- **PRECHECK-4:** The Verifier MUST change the pre-apply check input schema only by publishing it under a new version, as `docs/schemas/pre-apply-v<N>.json` with a higher `<N>`.
  Check: inspection, in the review of #258.
- **PRECHECK-5:** When the Pipeline rejects a change set under PRECHECK-3, the Pipeline MUST NOT run the remaining checks.
  Test: `pre_apply_checks_see_every_path_and_refuse_before_apply`
- **PRECHECK-6:** When a pre-apply check exceeds its timeout, the Verifier MUST terminate its process group, as [VERIFY-6](verification.md) does for a verification command.
  Check: inspection, in the review of #258.

## Non-goals

- Giving a check file content; it sees paths and kinds of change only.
- Sandboxing the checks; like verification commands, they run with the Developer's privileges.

## Related decisions

- [malefica-boundary](../decisions/malefica-boundary.md)
- [gate-pipeline](../decisions/gate-pipeline.md)
- [project-trust](../decisions/project-trust.md)

## History

- 2026-12-25: first recorded, from VERIFY-12 to VERIFY-15 in [verification](verification.md), which it split from; after the cold read, PRECHECK-1 to PRECHECK-4 name the step's area, both trust rules, a move's entry, the output, and the schema's file, and PRECHECK-5 and PRECHECK-6 state what PRECHECK-3 and the Verifier's timeout rule already implied, because each requirement should hold one testable behaviour (#233).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/pre-apply-checks.md).
