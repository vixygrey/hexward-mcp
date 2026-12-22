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

- **STATS-1:** WHEN a session ends, THE Stats MUST write a recap to the logbook with duration, edits, files, stale edits caught, rules held, secrets tokenized, verification results, and estimated tokens saved.
  Check: the test for Property 43.
- **STATS-2:** THE Stats MUST estimate tokens saved as the reference-tokenizer size of full reads of the files served minus the size of what was served, labelled as an estimate that assumes the agent would otherwise have read each served file in full.
  Check: the test for Property 43.
- **STATS-3:** WHEN the Developer runs `hexward recap [session]`, THE Stats MUST show the recap in the configured voice.
  Check: review of task 31.1.
- **STATS-4:** WHEN the Developer runs `hexward stats`, THE Stats MUST show totals per repository over a chosen period.
  Check: review of task 31.1.
- **STATS-5:** THE Stats MUST compute every figure from the logbook, so that recaps and stats always agree with it.
  Check: the test for Property 43.
- **STATS-6:** THE Stats MUST choose each reading's tarot card from the session's facts by the first matching row of the experience guide's card table, so that every session gets exactly one card and the same facts always get the same card.
  Check: the test for Property 52.

## Non-goals

- Sending stats anywhere; every figure comes from the local logbook.
- Exact token savings; the figure is an estimate.

## Related decisions

- [logbook](../decisions/logbook.md)
- [identity](../decisions/identity.md)

## History

- 2026-12-19: first recorded (#214).
