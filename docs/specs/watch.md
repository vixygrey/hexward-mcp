---
spec: watch
paths: [crates/hexward-tui/**]
anchored: false
---

# Watch

## Purpose

As a Developer, I want a live view of what my agents are doing that's genuinely nice to keep open.

**Capabilities:** F32

**Milestone:** M4

## Requirements

- **WATCH-1:** When the Developer runs `hexward watch`, the Watch MUST show a live feed of events, highlighted moments for safety catches, the coven view (which session holds which leases), session counters, and pending approvals, following [the experience guide](../experience.md#hexward-watch-m4).
  Test: `watch_state_is_a_pure_fold`
- **WATCH-2:** The Watch MUST let the Developer approve or deny the selected approval with one key, view its diff or review, and undo the last undo point after confirmation.
  Check: inspection, in the review of #159.
- **WATCH-3:** While events arrive at up to 100 per second, the Watch MUST finish writing the redrawn frame to the terminal within 50ms of each key press.
  Check: inspection, in the review of #159.
- **WATCH-4:** When run with `--plain` or without a terminal, the Watch MUST stream the same events as text lines.
  Check: inspection, in the review of #160.
- **WATCH-5:** The Watch MUST use the configured theme and voice and respect `NO_COLOR`, reduced motion, and screen-reader mode.
  Check: inspection, in the review of #158.
- **WATCH-6:** The Watch MUST compute what it shows, apart from the Developer's selection and scrolling, from the sequence of events the Daemon sends it alone, so that any split of the events into render ticks, and a newly started Watch receiving the same events, give the same display.
  Test: `watch_state_is_a_pure_fold`
- **WATCH-7:** The Watch MUST show each pending approval until an event reports it decided or expired.
  Test: `watch_state_is_a_pure_fold`

## Non-goals

- A web or graphical interface.

## Related decisions

- [identity](../decisions/identity.md)
- [decision-channel](../decisions/decision-channel.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/watch.md).
- 2026-12-22: WATCH-6 and WATCH-7 state that the display depends only on the Daemon's events and keeps pending approvals until an event reports them decided or expired, and the property Checks name their planned tests, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/watch.md).
- 2026-12-23: WATCH-3 gives its bound an event rate and a measuring point, and WATCH-1 links its guide section, because each requirement should hold one testable behaviour (#227); [the old text](https://github.com/vixygrey/hexward-mcp/blob/03901baf40b7f299c5e03a2c154c1f8a2f1322b8/docs/requirements/watch.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/watch.md).
