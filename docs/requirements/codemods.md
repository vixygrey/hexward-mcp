---
area: codemods
paths: [crates/hexward-insight/**]
anchored: false
---

# Structural codemods

## Purpose

As a Developer, I want the agent to make the same structural change in many places, correctly and all at once.

**Capabilities:** F26

**Milestone:** M3

## Requirements

- **CODEMOD-1:** When the agent calls `apply_pattern` with a language, a structural pattern, a rewrite template, and a scope, the Codemod_Engine MUST find every match in full-tier files of that language within the scope.
  Check: the property test `codemod_preview_equals_apply`.
- **CODEMOD-2:** When `dry_run` is set (the default), the Codemod_Engine MUST return a preview id and each match with its anchors and the proposed replacement, and record the matched lines as served.
  Check: the property test `codemod_preview_equals_apply`.
- **CODEMOD-3:** When the agent applies a codemod by its preview id, the Codemod_Engine MUST build one change set from that preview and submit it through the Pipeline.
  Check: the property test `codemod_preview_equals_apply`.
- **CODEMOD-4:** The Codemod_Engine MUST apply exactly the replacements shown in the preview, and if any matched file changed since the preview, the change set MUST be rejected as stale.
  Check: the property test `codemod_preview_equals_apply`.
- **CODEMOD-5:** If the number of files affected exceeds the configured threshold, the Pipeline MUST require approval.
  Check: review of task 20.1.

## Non-goals

- Matches in content-tier files, or across languages in one pattern.

## Related decisions

- [gate-pipeline](../decisions/gate-pipeline.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, and CODEMOD-5 opens in the EARS form, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/codemods.md).
- 2026-12-22: the property Checks name their planned property tests instead of design property numbers, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/codemods.md).
