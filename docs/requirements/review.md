---
area: review
paths: [crates/hexward-insight/**]
anchored: false
---

# Change review

## Purpose

As a Developer, I want a clear, consistent summary of every change, for me, the agent, and my pull requests.

**Capabilities:** F28

**Milestone:** M3

## Requirements

- **REVIEW-1:** When the agent calls `review` with a change set or an undo point range, the Reviewer MUST return symbols added, changed, removed, and renamed; public API signature changes; dependency changes; rules evaluated with results; and verification results.
  Check: the property test `reviews_are_deterministic`.
- **REVIEW-2:** The Reviewer MUST produce its summary deterministically from the index, journal, and logbook, without calling a model.
  Check: the property test `reviews_are_deterministic`.
- **REVIEW-3:** The Reviewer MUST render the summary as structured data for the agent, as an approval card section, and as Markdown with `hexward review --markdown` for pull request descriptions.
  Check: review of task 22.1.
- **REVIEW-4:** While `annotate.review` is enabled, the Reviewer MUST attach a review to every edit result.
  Check: review of task 22.1.

## Non-goals

- Summaries written by a model.

## Related decisions

- [no-model-calls](../decisions/no-model-calls.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/review.md).
- 2026-12-22: the property Checks name their planned property tests instead of design property numbers, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/review.md).
- 2026-12-23: REVIEW-4 leads with its condition, because each requirement should hold one testable behaviour (#227); [the old text](https://github.com/vixygrey/hexward-mcp/blob/03901baf40b7f299c5e03a2c154c1f8a2f1322b8/docs/requirements/review.md).
