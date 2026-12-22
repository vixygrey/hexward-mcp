---
area: change-sets
paths: [crates/hexward-edit/**]
anchored: false
---

# Change sets

## Purpose

As a Developer, I want multi-file changes applied all or nothing, so that a failed refactor never leaves my tree half-changed.

**Capabilities:** F12

**Milestone:** M0

## Requirements

- **CHANGE-1:** THE Edit_Engine MUST accept change sets containing line edits (replace, remove, insert before or after an anchor) and file operations (create, delete, move).
  Check: the test for Property 4.
- **CHANGE-2:** THE Edit_Engine MUST apply a change set through the Pipeline, so that either every edit and operation in it takes effect or none does.
  Check: the test for Property 5.
- **CHANGE-3:** WHEN a change set creates a file, THE Edit_Engine MUST reject it if the path exists.
  Check: the test for Property 6.
- **CHANGE-4:** WHEN a change set deletes a file, THE Edit_Engine MUST require the file token served for that file and reject the delete if the file's current hash differs.
  Check: the test for Property 6.
- **CHANGE-5:** WHEN a change set moves a file, THE Edit_Engine MUST keep the file's identity and served lines and re-index it at its new path.
  Check: the test for Property 6.
- **CHANGE-6:** WHEN a change set is applied, THE Edit_Engine MUST return anchors for every new or changed line and THE Ledger MUST record them as served.
  Check: the tests for Properties 2 and 4.
- **CHANGE-7:** THE Edit_Engine MUST write each file through a temporary file and an atomic rename.
  Check: review of task 6.3.

## Non-goals

- Editing opaque files, which the host's native tools edit, or local-only files, which the Developer edits.

## Related decisions

- [gate-pipeline](../decisions/gate-pipeline.md)
- [undo](../decisions/undo.md)

## History

- 2026-12-19: first recorded (#214).
