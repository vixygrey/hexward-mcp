---
status: accepted
area: editing
scope: repo
---

# Gate pipeline

Every change set passes one pipeline with a single apply step, over checks in no fixed order.
Nothing before the apply step touches the working tree, and a failure there changes nothing.
The cost is that verification runs after the change reaches disk, since Hexward owns no sandbox.

## Decision

- The steps, in order: resolve, stale check, lease check (M4), privacy check (M2), rules (M1), [pre-apply check](malefica-boundary.md) (M1), approval (M1), apply, verify (M1), annotate (M3).
- Every step before apply returns a typed error on failure and changes nothing.
- Apply is the one step at which files change: it writes files through the [apply journal](undo.md) and updates the index, ledger, and logbook.
- A failing blocking verification keeps the change and tells the agent to fix forward, unless the project sets `on_blocking_failure = "undo"`.
- Edits, codemods, undos, and library calls all take the same pipeline.

## Options considered

- **One pipeline, one apply step (chosen):** exactly one moment when files change.
- **Verify before apply:** needs a sandbox Hexward doesn't own.

## Consequences

- Undo makes a change that failed verification cheap to reverse.

## History

- 2026-12-10: first recorded, from [ADR-0006](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0006-gate-pipeline.md), amended by ADR-0034 (#214).
- 2026-12-19: moved from ADR-0006 to this topic file (#214).
- 2027-01-01: the step at which files change is called the apply step, not the commit point, because the glossary gives it one name (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/decisions/gate-pipeline.md).
