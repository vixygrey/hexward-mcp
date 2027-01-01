---
spec: change-sets
paths: [crates/hexward-edit/**]
anchored: false
---

# Change sets

## Purpose

As a Developer, I want multi-file changes applied all or nothing, so that a failed refactor never leaves my tree half-changed.

**Capabilities:** F12

**Milestone:** M0

## Requirements

- **CHANGE-1:** The Edit_Engine MUST accept change sets containing line edits (replace, remove, insert before or after an anchor) and file operations (create, delete, move).
  Test: `edits_match_the_line_model`
- **CHANGE-2:** The Edit_Engine MUST apply a change set through the Pipeline, so that either every edit and operation in it takes effect or none does.
  Test: `change_sets_are_all_or_nothing`
- **CHANGE-3:** When a change set creates a file, the Edit_Engine MUST reject it if the path exists.
  Test: `file_operations_keep_the_index_one_to_one`
- **CHANGE-4:** When a change set deletes a file, the Edit_Engine MUST require the file token served for that file and reject the delete if the file's current hash differs.
  Test: `file_operations_keep_the_index_one_to_one`
- **CHANGE-5:** When a change set moves a file, the Edit_Engine MUST keep the file's identity and served lines and re-index it at its new path.
  Test: `file_operations_keep_the_index_one_to_one`
- **CHANGE-6:** When a change set is applied, the Edit_Engine MUST return anchors for every new or changed line.
  Test: `served_positions_stay_true_after_edits`, `edits_match_the_line_model`
- **CHANGE-7:** The Edit_Engine MUST write each file through a temporary file and an atomic rename.
  Check: inspection, in the review of #68.
- **CHANGE-8:** When the Edit_Engine applies a change set's line edits to a file, the Edit_Engine MUST write the file as its list of lines with each edit applied as the same list operation (replace, remove, or insert before or after a line), every anchor resolved against the file as it was before the change set, and no other change, keeping the file's line endings, encoding, and whether it ends with a newline ([line-anchors](../decisions/line-anchors.md)).
  Test: `edits_match_the_line_model`
- **CHANGE-9:** When a change set is applied, the Ledger MUST record the anchors returned for its new and changed lines as served.
  Test: `served_positions_stay_true_after_edits`, `edits_match_the_line_model`
- **CHANGE-10:** If one change set's replace and remove edits, including those its symbol edits become (SYMEDIT-3), target a line more than once, in one edit or several, once their anchors are resolved and relocated (ANCHOR-5, ANCHOR-9, [line-anchors](../decisions/line-anchors.md)), the Edit_Engine MUST reject the change set with the error code `overlapping`, naming for each such line its file, its number as an anchor gives it in the file before the change set, and each edit that targets it, as the edit's list (line or symbol edits) and its index there, counted from 0.
  Test: `edits_match_the_line_model`
  Example: two identical replaces of line 5 are rejected.
- **CHANGE-11:** When two or more inserts in one change set, including those its symbol edits become, land between the same two lines of the file before the change set, or before its first line, or after its last, the Edit_Engine MUST apply them in the order the change set lists them, line edits before symbol edits.
  Test: `edits_match_the_line_model`
  Example: inserts listed as "before line 12: B" then "after line 11: A" give A after B.
- **CHANGE-12:** When a change set inserts lines before or after a line it also replaces or removes, the Edit_Engine MUST place them before or after that line's replacement, or where the removed line was, with inserts before the line ahead of inserts after it.
  Test: `edits_match_the_line_model`
  Example: replacing line 11 with X, then "after line 11: A" and "before line 12: B", gives X, A, B, line 12.

## Non-goals

- Editing opaque files, which the host's native tools edit, or local-only files, which the Developer edits.

## Related decisions

- [gate-pipeline](../decisions/gate-pipeline.md)
- [line-anchors](../decisions/line-anchors.md)
- [undo](../decisions/undo.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/change-sets.md).
- 2026-12-22: CHANGE-8 states the line model the edits follow, and the property Checks name their planned tests, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/change-sets.md).
- 2026-12-23: CHANGE-9 split out of CHANGE-6, because each requirement should hold one testable behaviour (#227); [the old text](https://github.com/vixygrey/hexward-mcp/blob/03901baf40b7f299c5e03a2c154c1f8a2f1322b8/docs/requirements/change-sets.md).
- 2026-12-27: CHANGE-10 to CHANGE-12 say what an overlapping change set does and where inserts land, because CHANGE-8 left both open (#231); [the old text](https://github.com/vixygrey/hexward-mcp/blob/400b380111a1ae2f5b310f37a9bfd4b3f3889c24/docs/requirements/change-sets.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/change-sets.md).
