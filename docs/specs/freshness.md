---
spec: freshness
paths: [crates/hexward-index/**]
anchored: false
---

# Freshness

## Purpose

As a Developer, I want every answer to match my files right now, even after branch switches or edits outside Hexward.

**Capabilities:** F05

**Milestone:** M0

## Requirements

- **FRESH-1:** When the Daemon starts, the Index_Validator MUST compare each indexed file's size and modification time with stored values, hash only files that differ, and re-index only files whose hash changed.
  Test: `the_index_equals_a_fresh_index`
- **FRESH-2:** When the filesystem reports a change to a tracked file, the Index_Validator MUST re-validate that file.
  Test: `the_index_equals_a_fresh_index`
- **FRESH-3:** When the repository's `HEAD` (found through the git directory, which a linked worktree names in its `.git` file) or a ref it points at changes, the Index_Validator MUST re-validate the files git reports as changed between the old and new commits, falling back to a full stat scan when that list is unavailable.
  Check: inspection, in the review of #47.
- **FRESH-4:** When any tool is about to return a file's lines, outline, symbols, or references, the Index_Validator MUST check that file's size and modification time and re-index it first if they changed.
  Test: `queries_reflect_disk`
- **FRESH-5:** While a bulk re-validation is running, the Index_Validator MUST make a query touching a pending file wait for it, up to a configured timeout (default 10 seconds), after which the query fails with a typed error.
  Check: inspection, in the review of #48.
- **FRESH-6:** If a path is configured as having unreliable timestamps, the Index_Validator MUST compare file hashes instead.
  Check: inspection, in the review of #48.
- **FRESH-7:** When a file changes other than through Hexward, the Ledger MUST drop every session's served lines for that file.
  Test: `queries_reflect_disk`
- **FRESH-8:** While a file is racy (its stored modification time is not older than the check that recorded it by at least the filesystem's timestamp granularity), the Index_Validator MUST compare its hash on every check ([freshness](../decisions/freshness.md)).
  Test: `queries_reflect_disk`
- **FRESH-9:** When the Index_Validator has validated every tracked file and no file changed during that validation, the Index_Validator MUST leave the file, symbol, reference, and import rows equal to those a fresh indexing of the current tree would record, apart from row ids ([freshness](../decisions/freshness.md)).
  Test: `file_operations_keep_the_index_one_to_one`, `the_index_equals_a_fresh_index`
- **FRESH-10:** When a file changes other than through Hexward, the MCP_Adapter MUST include a notice naming the file in the next result of each session that had been served lines of it.
  Test: `queries_reflect_disk`

## Non-goals

- Promising that a result can't go stale after it is returned; the stale check on edit catches that (ANCHOR-4).

## Related decisions

- [freshness](../decisions/freshness.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, and FRESH-6 and FRESH-8 open in the EARS form, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/freshness.md).
- 2026-12-22: FRESH-9 states that a validated index equals a fresh indexing, and the property Checks name their planned tests, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/freshness.md).
- 2026-12-23: FRESH-10 split out of FRESH-7; and FRESH-5 gives each bound a value or a link, because each requirement should hold one testable behaviour (#227); [the old text](https://github.com/vixygrey/hexward-mcp/blob/03901baf40b7f299c5e03a2c154c1f8a2f1322b8/docs/requirements/freshness.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/freshness.md).
