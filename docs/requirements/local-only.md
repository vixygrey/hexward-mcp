---
area: local-only
paths: [crates/hexward-privacy/src/privacy_guard.rs, crates/hexward-privacy/src/privacy_guard/**]
anchored: true
---

# Local-only files

## Purpose

As a Developer, I want some files never to be shown to the agent at all.

**Capabilities:** F24

**Milestone:** M2

## Requirements

- **LOCAL-1:** If a path matches `privacy.local`, the Privacy_Guard MUST return only a withheld notice with the path and size from any tool that would serve its contents.
  Check: the property test `local_only_files_are_never_served`.
- **LOCAL-2:** The Grep_Engine MUST exclude local-only files from results and report how many were excluded.
  Check: the property test `grep_equals_a_reference_scan`.
- **LOCAL-3:** The Outliner and Ref_Graph MUST NOT serve symbols or signatures from local-only files.
  Check: the property test `local_only_files_are_never_served`.
- **LOCAL-4:** When a native tool would read a local-only file, the Hook_Adapter MUST deny it.
  Check: the property test `hook_decisions_equal_policy`.
- **LOCAL-5:** The Edit_Engine MUST reject any change set that edits, deletes, moves, or creates a local-only file; the Developer changes those files directly.
  Check: the property test `local_only_files_are_never_served`.
- **LOCAL-6:** If the Daemon cannot be reached, the Hook_Adapter MUST evaluate `privacy.local` from configuration files and deny native reads of matching paths.
  Check: the property test `hook_decisions_equal_policy`.

## Non-goals

- Hiding that a local-only file exists; its path and size are shown.
- Encrypting local-only files on disk.

## Related decisions

- [secret-tokens](../decisions/secret-tokens.md)
- [native-writes](../decisions/native-writes.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, and LOCAL-1 opens in the EARS form, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/local-only.md).
- 2026-12-22: the property Checks name their planned property tests instead of design property numbers, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/local-only.md).
