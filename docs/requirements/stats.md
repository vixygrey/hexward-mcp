---
area: stats
paths: [crates/hexward-stats/**]
anchored: false
---

# Stats and recaps

## Purpose

As a Developer, I want to see what Hexward has done for me.

**Capabilities:** F35

**Milestone:** M5

## Requirements

- **STATS-1:** When a session ends, the Stats MUST write a recap to the logbook with duration, edits, files, stale edits caught, rules held, secrets tokenized, verification results, and estimated tokens saved.
  Check: the test for Property 43.
- **STATS-2:** The Stats MUST estimate tokens saved as the reference-tokenizer size of full reads of the files served minus the size of what was served, labelled as an estimate that assumes the agent would otherwise have read each served file in full.
  Check: the test for Property 43.
- **STATS-3:** When the Developer runs `hexward recap [session]`, the Stats MUST show the recap in the configured voice.
  Check: review of task 31.1.
- **STATS-4:** When the Developer runs `hexward stats`, the Stats MUST show totals per repository over a chosen period.
  Check: review of task 31.1.
- **STATS-5:** The Stats MUST compute every figure from the logbook, so that recaps and stats always agree with it.
  Check: the test for Property 43.
- **STATS-6:** The Stats MUST choose each reading's tarot card from the session's facts by the first matching row of the experience guide's card table, so that every session gets exactly one card and the same facts always get the same card.
  Check: the test for Property 52.

## Non-goals

- Sending stats anywhere; every figure comes from the local logbook.
- Exact token savings; the figure is an estimate.

## Related decisions

- [logbook](../decisions/logbook.md)
- [identity](../decisions/identity.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/stats.md).
