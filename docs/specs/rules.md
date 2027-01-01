---
spec: rules
paths: [crates/hexward-rules/**]
anchored: false
---

# Rules engine

## Purpose

As a Developer, I want project rules enforced in code, so that no prompt can talk its way around them.

**Capabilities:** F18

**Milestone:** M1

## Requirements

- **RULES-1:** The Rules_Engine MUST load rules from `hexward.toml` and any extended policy packs.
  Check: inspection, in the review of #99.
- **RULES-2:** The Rules_Engine MUST support path rules (deny, require approval, or allow edits to matching paths), pattern rules (structural code patterns forbidden or flagged in matching paths), dependency rules (new entries in recognized manifests denied, flagged, or requiring approval), rewrite limits (a maximum fraction and count of a file's lines changed in one change set), and command rules (shell command patterns for hooks).
  Test: `rules_equal_a_reference_matcher_and_block_before_apply`
- **RULES-3:** The Rules_Engine MUST evaluate rules on the proposed post-change content without calling a model.
  Test: `rules_equal_a_reference_matcher_and_block_before_apply`
- **RULES-4:** The rules MUST each have a severity of `block`, `approve`, or `warn`.
  Check: inspection, in the review of #99.
- **RULES-5:** When a `block` rule matches, the Pipeline MUST reject the change set before the apply step and return each violation with the rule id, path, anchor, and message.
  Test: `rules_equal_a_reference_matcher_and_block_before_apply`
- **RULES-6:** When a `warn` rule matches, the Pipeline MUST apply the change set and include the warning in the result.
  Test: `rules_equal_a_reference_matcher_and_block_before_apply`
- **RULES-7:** When the Developer runs `hexward rules check [paths]`, the Rules_Engine MUST evaluate rules against the current files and report violations without changing anything.
  Check: inspection, in the review of #100.
- **RULES-8:** The Pipeline MUST require approval for any change set that touches `hexward.toml`, a policy pack file loaded by path, or a host configuration file written by `hexward init --host`, regardless of configuration ([protected-paths](../decisions/protected-paths.md)).
  Test: `protected_paths_change_only_with_approval`
- **RULES-9:** The Pipeline MUST reject any change set that touches `.hexward/` or `.git/`.
  Test: `protected_paths_change_only_with_approval`

## Non-goals

- Rules that need a model to judge them.
- Treating command rules as a security boundary; they are best-effort, and the host's sandbox is the boundary.

## Related decisions

- [protected-paths](../decisions/protected-paths.md)
- [native-writes](../decisions/native-writes.md)
- [no-model-calls](../decisions/no-model-calls.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, and RULES-4 opens in the EARS form, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/rules.md).
- 2026-12-22: the property Checks name their planned property tests instead of design property numbers, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/rules.md).
- 2027-01-01: RULES-5 calls the step at which files change the apply step, not the commit point, because the glossary gives it one name (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/rules.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/3627c6de16eb2e5ae77e010509487d2cdca7d34d/docs/specs/rules.md).
