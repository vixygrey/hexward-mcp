---
area: freshness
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
  Check: the test for Property 9.
- **FRESH-2:** When the filesystem reports a change to a tracked file, the Index_Validator MUST re-validate that file.
  Check: the test for Property 9.
- **FRESH-3:** When the repository's `HEAD` (found through the git directory, which a linked worktree names in its `.git` file) or a ref it points at changes, the Index_Validator MUST re-validate the files git reports as changed between the old and new commits, falling back to a full stat scan when that list is unavailable.
  Check: review of task 4.1.
- **FRESH-4:** When any tool is about to return a file's lines, outline, symbols, or references, the Index_Validator MUST check that file's size and modification time and re-index it first if they changed.
  Check: the test for Property 11.
- **FRESH-5:** While a bulk re-validation is running, the Index_Validator MUST make a query touching a pending file wait for it, up to a configured timeout, after which the query fails with a typed error.
  Check: review of task 4.2.
- **FRESH-6:** If a path is configured as having unreliable timestamps, the Index_Validator MUST compare file hashes instead.
  Check: review of task 4.2.
- **FRESH-7:** When a file changes other than through Hexward, the Ledger MUST drop every session's served lines for that file and the MCP_Adapter MUST include a notice naming the file in each affected session's next result.
  Check: the test for Property 11.
- **FRESH-8:** While a file is racy (its stored modification time is not older than the check that recorded it by at least the filesystem's timestamp granularity), the Index_Validator MUST compare its hash on every check ([freshness](../decisions/freshness.md)).
  Check: the test for Property 11.

## Non-goals

- Promising that a result can't go stale after it is returned; the stale check on edit catches that (ANCHOR-4).

## Related decisions

- [freshness](../decisions/freshness.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, and FRESH-6 and FRESH-8 open in the EARS form, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/freshness.md).
