---
area: undo
paths: [crates/hexward-edit/**]
anchored: false
---

# Undo points

## Purpose

As a Developer, I want to undo the agent's last change in one step, without losing anything I changed by hand.

**Capabilities:** F20

**Milestone:** M1

## Requirements

- **UNDO-1:** WHEN a change set is applied, THE Journal MUST record an undo point with the original contents or absence of every touched path and the resulting file hashes ([undo](../decisions/undo.md)).
  Check: the test for Property 28.
- **UNDO-2:** WHEN `undo` is called by the agent or `hexward undo` by the Developer, THE Journal MUST restore the most recent undo point, or the one named, and re-index the touched files.
  Check: the test for Property 28.
- **UNDO-3:** IF a file in the undo point has changed since the change set was applied, THEN THE Journal MUST ask the Developer to keep their version, undo anyway, or cancel, and MUST NOT overwrite the file without that decision.
  Check: the test for Property 28.
- **UNDO-4:** WHEN an undo is requested without a Developer present, THE Journal MUST apply the unattended policy and cancel on conflict.
  Check: the test for Property 28.
- **UNDO-5:** THE Journal MUST keep undo points within the configured window (default 50 undo points or 7 days) and report when a requested undo point has expired.
  Check: review of task 12.1.
- **UNDO-6:** THE Journal MUST record each undo as its own undo point, so that an undo can be undone.
  Check: the test for Property 28.
- **UNDO-7:** THE Journal MUST accept the keep, undo anyway, or cancel decision only through the channels in APPROVE-8.
  Check: the test for Property 46.
- **UNDO-8:** THE Journal MUST apply an undo through the Pipeline, with its conflict check in place of the stale check, so that the lease, privacy, rules, pre-apply check, and approval gates apply to it as to any change set.
  Check: the test for Property 28.

## Non-goals

- Undoing changes made outside Hexward.
- Keeping undo points past the configured window.

## Related decisions

- [undo](../decisions/undo.md)
- [decision-channel](../decisions/decision-channel.md)

## History

- 2026-12-19: first recorded (#214).
