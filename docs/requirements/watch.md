---
area: watch
paths: [crates/hexward-tui/**]
anchored: false
---

# Watch

## Purpose

As a Developer, I want a live view of what my agents are doing that's genuinely nice to keep open.

**Capabilities:** F32

**Milestone:** M4

## Requirements

- **WATCH-1:** When the Developer runs `hexward watch`, the Watch MUST show a live feed of events, highlighted moments for safety catches, the coven view (which session holds which leases), session counters, and pending approvals, following the experience guide.
  Check: the test for Property 41.
- **WATCH-2:** The Watch MUST let the Developer approve or deny the selected approval with one key, view its diff or review, and undo the last undo point after confirmation.
  Check: review of task 27.2.
- **WATCH-3:** The Watch MUST keep responding to input within 50ms while events arrive.
  Check: review of task 27.2.
- **WATCH-4:** When run with `--plain` or without a terminal, the Watch MUST stream the same events as text lines.
  Check: review of task 27.3.
- **WATCH-5:** The Watch MUST use the configured theme and voice and respect `NO_COLOR`, reduced motion, and screen-reader mode.
  Check: review of task 27.1.

## Non-goals

- A web or graphical interface.

## Related decisions

- [identity](../decisions/identity.md)
- [decision-channel](../decisions/decision-channel.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/watch.md).
