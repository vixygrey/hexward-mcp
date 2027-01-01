---
spec: codemods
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
  Test: `codemod_preview_equals_apply`
- **CODEMOD-2:** When `dry_run` is set (the default), the Codemod_Engine MUST return a preview id and each match with its anchors and the proposed replacement, and record the matched lines as served.
  Test: `codemod_preview_equals_apply`
- **CODEMOD-3:** When the agent applies a codemod by its preview id, the Codemod_Engine MUST build one change set from that preview and submit it through the Pipeline.
  Test: `codemod_preview_equals_apply`
- **CODEMOD-4:** When the agent applies a codemod preview, the Codemod_Engine MUST apply exactly the replacements shown in the preview.
  Test: `codemod_preview_equals_apply`
- **CODEMOD-5:** If a codemod's change set modifies more than the configured number of files (default 20), the Pipeline MUST require approval.
  Check: inspection, in the review of #142.
- **CODEMOD-6:** If any file a codemod preview matched has changed since the preview, the Codemod_Engine MUST reject the apply as stale.
  Test: `codemod_preview_equals_apply`

## Non-goals

- Matches in content-tier files, or across languages in one pattern.

## Related decisions

- [gate-pipeline](../decisions/gate-pipeline.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, and CODEMOD-5 opens in the EARS form, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/codemods.md).
- 2026-12-22: the property Checks name their planned property tests instead of design property numbers, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/codemods.md).
- 2026-12-23: CODEMOD-6 split out of CODEMOD-4; and CODEMOD-5 gives each bound a value or a link, because each requirement should hold one testable behaviour (#227); [the old text](https://github.com/vixygrey/hexward-mcp/blob/03901baf40b7f299c5e03a2c154c1f8a2f1322b8/docs/requirements/codemods.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/codemods.md).
