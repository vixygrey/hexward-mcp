---
spec: stats
paths: [crates/hexward-stats/**]
anchored: false
---

# Stats and recaps

## Purpose

As a Developer, I want to see what Hexward has done for me.

**Capabilities:** F35

**Milestone:** M5

## Requirements

- **STATS-1:** When a session ends, the Stats MUST write a recap to the logbook with duration, edits, files, stale edits caught, rules held, secrets tokenized, verification results, and estimated tokens saved (STATS-2).
  Test: `stats_agree_with_the_logbook`
- **STATS-2:** The Stats MUST estimate tokens saved as the reference-tokenizer (`cl100k_base`) size of full reads of the files served minus the size of what was served, labelled as an estimate that assumes the agent would otherwise have read each served file in full.
  Test: `stats_agree_with_the_logbook`
- **STATS-3:** When the Developer runs `hexward recap [session]`, the Stats MUST show the recap in the configured voice.
  Check: inspection, in the review of #167.
- **STATS-4:** When the Developer runs `hexward stats`, the Stats MUST show totals per repository over a chosen period.
  Check: inspection, in the review of #167.
- **STATS-5:** The Stats MUST compute every figure from the logbook, so that recaps and stats always agree with it.
  Test: `stats_agree_with_the_logbook`
- **STATS-6:** The Stats MUST choose each reading's tarot card from the session's facts by the first matching row of [the experience guide's card table](../experience.md#readings-session-recaps-m5), so that every session gets exactly one card and the same facts always get the same card.
  Test: `every_reading_draws_exactly_one_card`

## Non-goals

- Sending stats anywhere; every figure comes from the local logbook.
- Exact token savings; the figure is an estimate.

## Related decisions

- [logbook](../decisions/logbook.md)
- [identity](../decisions/identity.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/stats.md).
- 2026-12-22: the property Checks name their planned property tests instead of design property numbers, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/stats.md).
- 2026-12-23: STATS-1, STATS-2, and STATS-6 give each bound a value or a link, because each requirement should hold one testable behaviour (#227); [the old text](https://github.com/vixygrey/hexward-mcp/blob/03901baf40b7f299c5e03a2c154c1f8a2f1322b8/docs/requirements/stats.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/stats.md).
