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

- **FRESH-1:** WHEN the Daemon starts, THE Index_Validator MUST compare each indexed file's size and modification time with stored values, hash only files that differ, and re-index only files whose hash changed.
  Check: the test for Property 9.
- **FRESH-2:** WHEN the filesystem reports a change to a tracked file, THE Index_Validator MUST re-validate that file.
  Check: the test for Property 9.
- **FRESH-3:** WHEN the repository's `HEAD` (found through the git directory, which a linked worktree names in its `.git` file) or a ref it points at changes, THE Index_Validator MUST re-validate the files git reports as changed between the old and new commits, falling back to a full stat scan when that list is unavailable.
  Check: review of task 4.1.
- **FRESH-4:** WHEN any tool is about to return a file's lines, outline, symbols, or references, THE Index_Validator MUST check that file's size and modification time and re-index it first if they changed.
  Check: the test for Property 11.
- **FRESH-5:** WHILE a bulk re-validation is running, THE Index_Validator MUST make a query touching a pending file wait for it, up to a configured timeout, after which the query fails with a typed error.
  Check: review of task 4.2.
- **FRESH-6:** WHERE a path is configured as having unreliable timestamps, THE Index_Validator MUST compare file hashes instead.
  Check: review of task 4.2.
- **FRESH-7:** WHEN a file changes other than through Hexward, THE Ledger MUST drop every session's served lines for that file and THE MCP_Adapter MUST include a notice naming the file in each affected session's next result.
  Check: the test for Property 11.
- **FRESH-8:** WHERE a file is racy (its stored modification time is not older than the check that recorded it by at least the filesystem's timestamp granularity), THE Index_Validator MUST compare its hash on every check until it settles ([freshness](../decisions/freshness.md)).
  Check: the test for Property 11.

## Non-goals

- Promising that a result can't go stale after it is returned; the stale check on edit catches that (ANCHOR-4).

## Related decisions

- [freshness](../decisions/freshness.md)

## History

- 2026-12-19: first recorded (#214).
