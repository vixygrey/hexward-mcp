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

- **PIPE-1:** The Pipeline MUST process every change set in the order resolve, stale check, lease check, privacy check, rules, pre-apply check, approval, apply, verify, annotate ([gate-pipeline](../decisions/gate-pipeline.md), [malefica-boundary](../decisions/malefica-boundary.md)); in M0 only resolve, stale check, and apply are active, and each other step becomes active in the milestone of the component that registers it.
  Check: the property test `the_pipeline_never_touches_files_before_apply`.
- **PIPE-2:** The Pipeline MUST NOT modify the working tree before the apply step.
  Check: the property test `the_pipeline_never_touches_files_before_apply`.
- **PIPE-3:** If any step before apply fails, the Pipeline MUST return a typed error and leave files, index, and ledgers unchanged.
  Check: the property tests `change_sets_are_all_or_nothing`, `the_pipeline_never_touches_files_before_apply`, and `pre_apply_checks_see_every_path_and_refuse_before_apply`.
- **PIPE-4:** The Pipeline MUST perform the apply step as one Writer_Task transaction covering the index, ledger remapping, and the apply journal entry's commit mark, and MUST append the change set's logbook entries after that transaction commits (M2).
  Check: the property test `change_sets_are_all_or_nothing`.
- **PIPE-5:** If writing any file fails during apply, the Pipeline MUST restore every file it already wrote in that change set and roll back the transaction.
  Check: the property test `change_sets_are_all_or_nothing`.
- **PIPE-6:** The Pipeline MUST be the only path by which Hexward changes a file.
  Check: the property test `the_pipeline_never_touches_files_before_apply`.
- **PIPE-7:** The Pipeline MUST durably write an apply journal entry with the original content or absence and the intended content hash of every touched path before renaming any file into place ([undo](../decisions/undo.md)).
  Check: the property test `change_sets_are_all_or_nothing`.
- **PIPE-8:** When the Daemon starts and finds an apply journal entry that never committed, the Pipeline MUST restore each touched path whose content equals the intended content to its original, leave paths that already hold their original, and report any other path for the Developer to resolve without overwriting it.
  Check: the property test `change_sets_are_all_or_nothing`.
- **PIPE-9:** While a change set is being applied, the Index_Validator MUST defer re-validation of its paths until the apply transaction commits, and then treat only content that differs from the committed result as an external change.
  Check: the property test `served_positions_stay_true_after_edits`.

## Non-goals

- Verifying a change before it reaches disk; Hexward owns no sandbox.

## Related decisions

- [gate-pipeline](../decisions/gate-pipeline.md)
- [undo](../decisions/undo.md)
- [malefica-boundary](../decisions/malefica-boundary.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/gate-pipeline.md).
- 2026-12-22: the property Checks name their planned property tests instead of design property numbers, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/gate-pipeline.md).
