---
area: verification
paths: [crates/hexward-rules/**]
anchored: false
---

# Verification commands

## Purpose

As a Developer, I want my project's own build, lint, and test commands run after the agent's changes, and my own checks run before them, so that broken changes come straight back to it and refused changes never land.

**Capabilities:** F19

**Milestone:** M1

## Requirements

- **VERIFY-1:** The Verifier MUST run the verification commands declared in `hexward.toml`, each with a name, command, mode (`blocking` or `advisory`), scope (`change` or `full`), and timeout.
  Check: review of task 11.1.
- **VERIFY-2:** When a change set is applied, the Verifier MUST run change-scoped commands and attach their results to the edit result.
  Check: the test for Property 27.
- **VERIFY-3:** When a blocking command fails, the Verifier MUST return the failure output, trimmed to a configured size, and by default keep the change.
  Check: the test for Property 27.
- **VERIFY-4:** If `on_blocking_failure = "undo"` is configured, the Verifier MUST undo the change set when a blocking command fails and report both.
  Check: the test for Property 27.
- **VERIFY-5:** When the agent calls `verify`, the Verifier MUST run the requested scope and return the results.
  Check: review of task 11.2.
- **VERIFY-6:** When a command exceeds its timeout, the Verifier MUST terminate its process group and report a timeout.
  Check: the test for Property 27.
- **VERIFY-7:** When `verify` is called with scope `full`, the Verifier MUST run every declared command, including commands whose scope is `full`.
  Check: review of task 11.2.
- **VERIFY-8:** The Verifier MUST run commands in the repository root with the Developer's environment, and the documentation MUST state that they run with the Developer's privileges.
  Check: review of task 11.1.
- **VERIFY-9:** The Verifier MUST NOT run a command declared in project configuration or a policy pack until the Developer has trusted that exact declaration with `hexward trust`, and MUST report each untrusted verification command as skipped with a hint ([project-trust](../decisions/project-trust.md)).
  Check: the test for Property 48.
- **VERIFY-10:** When a declared command changes, the Verifier MUST treat it as untrusted until the Developer trusts it again.
  Check: the test for Property 48.
- **VERIFY-11:** If a change-scoped command sets `wait = false`, the Verifier MUST run it in the background, return the edit result with a pending verification id, and deliver the outcome in the session's next tool result and through `verify`.
  Check: the test for Property 27.
- **VERIFY-12:** If `hexward.toml` declares pre-apply checks, each with a name, command, and timeout (default 10 seconds), the Verifier MUST run each one, in declaration order, in the Pipeline's pre-apply check step of every change set, whatever its source, in the repository root with the Developer's environment ([malefica-boundary](../decisions/malefica-boundary.md)).
  Check: review of task 11.6.
- **VERIFY-13:** The Verifier MUST give each pre-apply check, on standard input, one JSON document matching a published, versioned schema, containing the session label, the source of the change set (`edit`, `undo`, or, from M3, `codemod`), and every repository-relative path the change set touches after the resolve step, each with its kind of change (`modify`, `create`, `delete`, or `move` with its source path), and no file content.
  Check: the test for Property 53.
- **VERIFY-14:** If a pre-apply check exits with a status other than zero, is terminated by a signal, exceeds its timeout, cannot be started, or is not trusted under VERIFY-9, the Pipeline MUST reject the change set before the approval step, with the check's name and its output trimmed to the configured size, and MUST NOT run the remaining checks.
  Check: the test for Property 53.
- **VERIFY-15:** The Verifier MUST change the pre-apply check input schema only with a schema version change documented in the repository.
  Check: review of task 11.6.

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
