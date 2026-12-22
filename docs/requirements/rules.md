---
area: rules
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
  Check: review of task 10.1.
- **RULES-2:** The Rules_Engine MUST support path rules (deny, require approval, or allow edits to matching paths), pattern rules (structural code patterns forbidden or flagged in matching paths), dependency rules (new entries in recognized manifests denied, flagged, or requiring approval), rewrite limits (a maximum fraction and count of a file's lines changed in one change set), and command rules (shell command patterns for hooks).
  Check: the test for Property 26.
- **RULES-3:** The Rules_Engine MUST evaluate rules on the proposed post-change content without calling a model.
  Check: the test for Property 26.
- **RULES-4:** The rules MUST each have a severity of `block`, `approve`, or `warn`.
  Check: review of task 10.1.
- **RULES-5:** When a `block` rule matches, the Pipeline MUST reject the change set before the commit point and return each violation with the rule id, path, anchor, and message.
  Check: the test for Property 26.
- **RULES-6:** When a `warn` rule matches, the Pipeline MUST apply the change set and include the warning in the result.
  Check: the test for Property 26.
- **RULES-7:** When the Developer runs `hexward rules check [paths]`, the Rules_Engine MUST evaluate rules against the current files and report violations without changing anything.
  Check: review of task 10.2.
- **RULES-8:** The Pipeline MUST require approval for any change set that touches `hexward.toml`, a policy pack file loaded by path, or a host configuration file written by `hexward init --host`, regardless of configuration ([protected-paths](../decisions/protected-paths.md)).
  Check: the test for Property 47.
- **RULES-9:** The Pipeline MUST reject any change set that touches `.hexward/` or `.git/`.
  Check: the test for Property 47.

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
