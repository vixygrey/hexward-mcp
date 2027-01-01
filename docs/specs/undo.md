---
spec: undo
paths: [crates/hexward-edit/**]
anchored: false
---

# Undo points

## Purpose

As a Developer, I want to undo the agent's last change in one step, without losing anything I changed by hand.

**Capabilities:** F20

**Milestone:** M1

## Requirements

- **UNDO-1:** When a change set is applied, the Journal MUST record an undo point with the original contents or absence of every touched path and the resulting file hashes ([undo](../decisions/undo.md)).
  Test: `undo_is_exact_and_never_clobbers`
- **UNDO-2:** When `undo` is called by the agent or `hexward undo` by the Developer, the Journal MUST restore the most recent undo point, or the one named, and re-index the touched files.
  Test: `undo_is_exact_and_never_clobbers`
- **UNDO-3:** If a file in the undo point has changed since the change set was applied, the Journal MUST ask the Developer to keep their version, undo anyway, or cancel, and MUST NOT overwrite the file without that decision.
  Test: `undo_is_exact_and_never_clobbers`
- **UNDO-4:** When an undo is requested without a Developer present, the Journal MUST apply the unattended policy and cancel on conflict.
  Test: `undo_is_exact_and_never_clobbers`
- **UNDO-5:** The Journal MUST keep undo points within the configured window (default 50 undo points or 7 days) and report when a requested undo point has expired.
  Check: inspection, in the review of #108.
- **UNDO-6:** The Journal MUST record each undo as its own undo point, so that an undo can be undone.
  Test: `undo_is_exact_and_never_clobbers`
- **UNDO-7:** The Journal MUST accept the keep, undo anyway, or cancel decision only through the channels in APPROVE-8.
  Test: `developer_decisions_need_a_developer_channel`
- **UNDO-8:** The Journal MUST apply an undo through the Pipeline, with its conflict check in place of the stale check, so that the lease, privacy, rules, pre-apply check, and approval gates apply to it as to any change set.
  Test: `undo_is_exact_and_never_clobbers`

## Non-goals

- Undoing changes made outside Hexward.
- Keeping undo points past the configured window.

## Related decisions

- [undo](../decisions/undo.md)
- [decision-channel](../decisions/decision-channel.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/undo.md).
- 2026-12-22: the property Checks name their planned property tests instead of design property numbers, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/undo.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/undo.md).
