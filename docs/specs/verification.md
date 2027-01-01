---
spec: verification
paths: [crates/hexward-rules/**]
anchored: false
---

# Verification commands

## Purpose

As a Developer, I want my project's own build, lint, and test commands run after the agent's changes, so that broken changes come straight back to it.
The checks that run before apply are in [pre-apply-checks](pre-apply-checks.md).

**Capabilities:** F19

**Milestone:** M1

## Requirements

- **VERIFY-1:** The Verifier MUST run the verification commands declared in `hexward.toml`, each with a name, command, mode (`blocking` or `advisory`), scope (`change` or `full`), and timeout.
  Check: inspection, in the review of #103.
- **VERIFY-2:** When a change set is applied, the Verifier MUST run its change-scoped commands, and no command whose scope is `full`, and attach their results to the edit result.
  Test: `verification_outcomes_follow_mode_and_scope`
- **VERIFY-3:** When a blocking command fails and `on_blocking_failure` is not `"undo"`, the Verifier MUST keep the change and return the failure output, trimmed by default to the last 16 KiB of its combined standard output and error, cut at a UTF-8 character boundary.
  Test: `verification_outcomes_follow_mode_and_scope`
- **VERIFY-4:** If `on_blocking_failure = "undo"` is configured and a blocking command fails, the Verifier MUST undo the change set and report both the failure and the undo.
  Test: `verification_outcomes_follow_mode_and_scope`
- **VERIFY-5:** When the agent calls `verify`, the Verifier MUST run the requested scope and return the results.
  Check: inspection, in the review of #104.
- **VERIFY-6:** When a command exceeds its timeout, the Verifier MUST terminate its process group and report a timeout.
  Test: `verification_outcomes_follow_mode_and_scope`
- **VERIFY-7:** When `verify` is called with scope `full`, the Verifier MUST run every declared command, including commands whose scope is `full`.
  Test: `verification_outcomes_follow_mode_and_scope`
- **VERIFY-8:** The Verifier MUST run commands in the repository root with the Developer's environment.
  Check: inspection, in the review of #103.
- **VERIFY-9:** The Verifier MUST NOT run a command declared in project configuration or a policy pack until the Developer has trusted that exact declaration with `hexward trust`, and MUST report each untrusted verification command as skipped with a hint ([project-trust](../decisions/project-trust.md)).
  Test: `untrusted_configuration_neither_runs_commands_nor_loosens_safety`
- **VERIFY-10:** When a declared command changes, the Verifier MUST treat it as untrusted until the Developer trusts it again.
  Test: `untrusted_configuration_neither_runs_commands_nor_loosens_safety`
- **VERIFY-11:** If a change-scoped command sets `wait = false`, the Verifier MUST run it in the background, return the edit result with a pending verification id, include the outcome in exactly one tool result, the session's first after the command finishes, and return it again whenever `verify` is called with that id.
  Test: `verification_outcomes_follow_mode_and_scope`
- **VERIFY-16:** The README MUST state that verification commands run with the Developer's privileges.
  Check: inspection, in the review of #103.

## Non-goals

- Evidence for a provenance tool; that is Malefica's job.
- Sandboxing the commands; they run with the Developer's privileges.

## Related decisions

- [project-trust](../decisions/project-trust.md)
- [malefica-boundary](../decisions/malefica-boundary.md)
- [gate-pipeline](../decisions/gate-pipeline.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, and VERIFY-4, VERIFY-11, and VERIFY-12 open in the EARS form, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/verification.md).
- 2026-12-22: VERIFY-2 keeps full-scope commands out of apply, VERIFY-11 delivers a background outcome in exactly one tool result, and the property Checks name their planned tests, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/verification.md).
- 2026-12-23: VERIFY-16 split out of VERIFY-8; VERIFY-3 and VERIFY-4 lead with their condition; and VERIFY-14 gives each bound a value or a link, because each requirement should hold one testable behaviour (#227); [the old text](https://github.com/vixygrey/hexward-mcp/blob/03901baf40b7f299c5e03a2c154c1f8a2f1322b8/docs/requirements/verification.md).
- 2026-12-25: retired VERIFY-12, now PRECHECK-1, because pre-apply checks split into [pre-apply-checks](pre-apply-checks.md) (#233); [the old text](https://github.com/vixygrey/hexward-mcp/blob/76baba5e70ed993d6a6a08fb4b66ae856a6f57c7/docs/requirements/verification.md).
- 2026-12-25: retired VERIFY-13, now PRECHECK-2, because pre-apply checks split into [pre-apply-checks](pre-apply-checks.md) (#233); [the old text](https://github.com/vixygrey/hexward-mcp/blob/76baba5e70ed993d6a6a08fb4b66ae856a6f57c7/docs/requirements/verification.md).
- 2026-12-25: retired VERIFY-14, now PRECHECK-3, because pre-apply checks split into [pre-apply-checks](pre-apply-checks.md) (#233); [the old text](https://github.com/vixygrey/hexward-mcp/blob/76baba5e70ed993d6a6a08fb4b66ae856a6f57c7/docs/requirements/verification.md).
- 2026-12-25: retired VERIFY-15, now PRECHECK-4, because pre-apply checks split into [pre-apply-checks](pre-apply-checks.md) (#233); [the old text](https://github.com/vixygrey/hexward-mcp/blob/76baba5e70ed993d6a6a08fb4b66ae856a6f57c7/docs/requirements/verification.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/verification.md).
