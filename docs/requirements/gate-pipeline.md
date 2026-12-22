---
area: gate-pipeline
paths: [crates/hexward-edit/src/pipeline.rs, crates/hexward-edit/src/pipeline/**]
anchored: true
---

# Gate pipeline

## Purpose

As a Developer, I want every change to pass the same checks in the same order, so that safety never depends on which tool the agent used.

**Capabilities:** F12, F18

**Milestone:** M0

## Requirements

- **PIPE-1:** THE Pipeline MUST process every change set in the order resolve, stale check, lease check, privacy check, rules, pre-apply check, approval, apply, verify, annotate ([gate-pipeline](../decisions/gate-pipeline.md), [malefica-boundary](../decisions/malefica-boundary.md)); in M0 only resolve, stale check, and apply are active, and each other step becomes active in the milestone of the component that registers it.
  Check: the test for Property 8.
- **PIPE-2:** THE Pipeline MUST NOT modify the working tree before the apply step.
  Check: the test for Property 8.
- **PIPE-3:** IF any step before apply fails, THEN THE Pipeline MUST return a typed error and leave files, index, and ledgers unchanged.
  Check: the tests for Properties 5, 8, and 53.
- **PIPE-4:** THE Pipeline MUST perform the apply step as one Writer_Task transaction covering the index, ledger remapping, and the apply journal entry's commit mark, and MUST append the change set's logbook entries after that transaction commits (M2).
  Check: the test for Property 5.
- **PIPE-5:** IF writing any file fails during apply, THEN THE Pipeline MUST restore every file it already wrote in that change set and roll back the transaction.
  Check: the test for Property 5.
- **PIPE-6:** THE Pipeline MUST be the only path by which Hexward changes a file.
  Check: the test for Property 8.
- **PIPE-7:** THE Pipeline MUST durably write an apply journal entry with the original content or absence and the intended content hash of every touched path before renaming any file into place ([undo](../decisions/undo.md)).
  Check: the test for Property 5.
- **PIPE-8:** WHEN the Daemon starts and finds an apply journal entry that never committed, THE Pipeline MUST restore each touched path whose content equals the intended content to its original, leave paths that already hold their original, and report any other path for the Developer to resolve without overwriting it.
  Check: the test for Property 5.
- **PIPE-9:** WHILE a change set is being applied, THE Index_Validator MUST defer re-validation of its paths until the apply transaction commits, and then treat only content that differs from the committed result as an external change.
  Check: the test for Property 2.

## Non-goals

- Verifying a change before it reaches disk; Hexward owns no sandbox.

## Related decisions

- [gate-pipeline](../decisions/gate-pipeline.md)
- [undo](../decisions/undo.md)
- [malefica-boundary](../decisions/malefica-boundary.md)

## History

- 2026-12-19: first recorded (#214).
