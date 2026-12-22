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

- **RULES-1:** THE Rules_Engine MUST load rules from `hexward.toml` and any extended policy packs.
  Check: review of task 10.1.
- **RULES-2:** THE Rules_Engine MUST support path rules (deny, require approval, or allow edits to matching paths), pattern rules (structural code patterns forbidden or flagged in matching paths), dependency rules (new entries in recognized manifests denied, flagged, or requiring approval), rewrite limits (a maximum fraction and count of a file's lines changed in one change set), and command rules (shell command patterns for hooks).
  Check: the test for Property 26.
- **RULES-3:** THE Rules_Engine MUST evaluate rules on the proposed post-change content without calling a model.
  Check: the test for Property 26.
- **RULES-4:** EACH rule MUST have a severity of `block`, `approve`, or `warn`.
  Check: review of task 10.1.
- **RULES-5:** WHEN a `block` rule matches, THE Pipeline MUST reject the change set before the commit point and return each violation with the rule id, path, anchor, and message.
  Check: the test for Property 26.
- **RULES-6:** WHEN a `warn` rule matches, THE Pipeline MUST apply the change set and include the warning in the result.
  Check: the test for Property 26.
- **RULES-7:** WHEN the Developer runs `hexward rules check [paths]`, THE Rules_Engine MUST evaluate rules against the current files and report violations without changing anything.
  Check: review of task 10.2.
- **RULES-8:** THE Pipeline MUST require approval for any change set that touches `hexward.toml`, a policy pack file loaded by path, or a host configuration file written by `hexward init --host`, regardless of configuration ([protected-paths](../decisions/protected-paths.md)).
  Check: the test for Property 47.
- **RULES-9:** THE Pipeline MUST reject any change set that touches `.hexward/` or `.git/`.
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
