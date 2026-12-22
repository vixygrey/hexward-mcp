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

- **LOCAL-1:** WHERE a path matches `privacy.local`, THE Privacy_Guard MUST return only a withheld notice with the path and size from any tool that would serve its contents.
  Check: the test for Property 33.
- **LOCAL-2:** THE Grep_Engine MUST exclude local-only files from results and report how many were excluded.
  Check: the test for Property 17.
- **LOCAL-3:** THE Outliner and Ref_Graph MUST NOT serve symbols or signatures from local-only files.
  Check: the test for Property 33.
- **LOCAL-4:** WHEN a native tool would read a local-only file, THE Hook_Adapter MUST deny it.
  Check: the test for Property 29.
- **LOCAL-5:** THE Edit_Engine MUST reject any change set that edits, deletes, moves, or creates a local-only file; the Developer changes those files directly.
  Check: the test for Property 33.
- **LOCAL-6:** IF the Daemon cannot be reached, THEN THE Hook_Adapter MUST evaluate `privacy.local` from configuration files and deny native reads of matching paths.
  Check: the test for Property 29.

## Non-goals

- Hiding that a local-only file exists; its path and size are shown.
- Encrypting local-only files on disk.

## Related decisions

- [secret-tokens](../decisions/secret-tokens.md)
- [native-writes](../decisions/native-writes.md)

## History

- 2026-12-19: first recorded (#214).
