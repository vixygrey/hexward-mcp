---
area: symbol-edits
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
  Check: the test for Property 7.
- **SYMEDIT-2:** When a symbol operation is validated, the Edit_Engine MUST require that the symbol's body hash equals the body hash at the time it was last served to the session.
  Check: the test for Property 7.
- **SYMEDIT-3:** The Edit_Engine MUST apply symbol operations as ordinary line edits inside the change set, through the same Pipeline.
  Check: the test for Property 4.

## Non-goals

- Refactorings across files such as renames; codemods cover repeated structural changes (CODEMOD-1).

## Related decisions

- [symbol-keys](../decisions/symbol-keys.md)
- [symbol-references](../decisions/symbol-references.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/symbol-edits.md).
