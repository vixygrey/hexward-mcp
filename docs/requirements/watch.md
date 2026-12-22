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

- **WATCH-1:** WHEN the Developer runs `hexward watch`, THE Watch MUST show a live feed of events, highlighted moments for safety catches, the coven view (which session holds which leases), session counters, and pending approvals, following the experience guide.
  Check: the test for Property 41.
- **WATCH-2:** THE Watch MUST let the Developer approve or deny the selected approval with one key, view its diff or review, and undo the last undo point after confirmation.
  Check: review of task 27.2.
- **WATCH-3:** THE Watch MUST keep responding to input within 50ms while events arrive.
  Check: review of task 27.2.
- **WATCH-4:** WHEN run with `--plain` or without a terminal, THE Watch MUST stream the same events as text lines.
  Check: review of task 27.3.
- **WATCH-5:** THE Watch MUST use the configured theme and voice and respect `NO_COLOR`, reduced motion, and screen-reader mode.
  Check: review of task 27.1.

## Non-goals

- A web or graphical interface.

## Related decisions

- [identity](../decisions/identity.md)
- [decision-channel](../decisions/decision-channel.md)

## History

- 2026-12-19: first recorded (#214).
