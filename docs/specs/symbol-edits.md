---
spec: symbol-edits
paths: [crates/hexward-edit/**]
anchored: false
---

# Symbol-level edits

## Purpose

As a Developer, I want the agent to replace or add whole functions by name, so that common edits take one step.

**Capabilities:** F13

**Milestone:** M0

## Requirements

- **SYMEDIT-1:** The Edit_Engine MUST accept `replace_symbol`, `insert_before_symbol`, and `insert_after_symbol` operations naming a symbol by its reference (SYMBOL-8).
  Test: `symbol_edits_require_a_current_body`
- **SYMEDIT-2:** When a symbol operation is validated, the Edit_Engine MUST require that the symbol's body hash equals the body hash at the time it was last served to the session.
  Test: `symbol_edits_require_a_current_body`
- **SYMEDIT-3:** The Edit_Engine MUST apply symbol operations as ordinary line edits inside the change set, through the same Pipeline.
  Test: `edits_match_the_line_model`

## Non-goals

- Refactorings across files such as renames; codemods cover repeated structural changes (CODEMOD-1).

## Related decisions

- [symbol-keys](../decisions/symbol-keys.md)
- [symbol-references](../decisions/symbol-references.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/symbol-edits.md).
- 2026-12-22: the property Checks name their planned property tests instead of design property numbers, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/symbol-edits.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/symbol-edits.md).
