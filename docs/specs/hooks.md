---
spec: hooks
paths: [crates/hexward-hooks/**]
anchored: true
---

# Host hooks and host setup

## Purpose

As a Developer, I want my agent's built-in tools held to the same rules, so that Hexward can't be bypassed.

**Capabilities:** F21

**Milestone:** M1

## Requirements

- **HOOK-1:** When the host calls `hexward hook --host <name>`, the Hook_Adapter MUST parse the host's event, obtain a decision from the Daemon, and reply in the host's format with allow, deny with a message, or ask ([native-writes](../decisions/native-writes.md)).
  Check: inspection, until the property test `hook_decisions_equal_policy` in #119 passes.
- **HOOK-2:** When a native tool would write (edit, create, delete, or move) any path inside the repository other than an opaque file and `hooks.native_edits` is `deny` (the default), the Hook_Adapter MUST deny it with a message pointing to the Hexward `edit` tool.
  Check: inspection, until the property test `hook_decisions_equal_policy` in #119 passes.
- **HOOK-3:** When a native tool would run a shell command, the Hook_Adapter MUST evaluate command rules and return their decision.
  Check: inspection, until the property test `hook_decisions_equal_policy` in #119 passes.
- **HOOK-4:** If the Daemon cannot be reached within the hook timeout (default 2 seconds), the Hook_Adapter MUST decide from configuration files alone: deny writes to protected paths, apply the configured fallback to other writes (`deny` by default), allow other reads, and log the event.
  Check: inspection, until the property test `hook_decisions_equal_policy` in #119 passes.
- **HOOK-5:** When the Developer runs `hexward init --host <name>`, the Onboarding MUST write that host's hook and permission configuration and show a diff of any file it changes.
  Check: inspection, in the review of #118.
- **HOOK-6:** The Hexward documentation and `hexward doctor` MUST report each supported host's tier: full, partial, or advisory.
  Check: inspection, in the review of #118.
- **HOOK-7:** The Hook_Adapter MUST support Claude Code at full tier in M1.
  Check: inspection, in the review of #117.
- **HOOK-8:** When `hexward init --host <name>` writes hook configuration that already contains other tools' hook entries, the Onboarding MUST keep those entries byte-for-byte, add Hexward's entries ahead of them for the same events, and show the resulting order ([malefica-boundary](../decisions/malefica-boundary.md)).
  Check: inspection, until the property test `host_installs_preserve_other_tools_hooks` in #120 passes.
- **HOOK-9:** The Hook_Adapter MUST return only its own decision and MUST NOT read or override other tools' hook decisions.
  Check: inspection, in the review of #118.
- **HOOK-10:** When `hexward doctor` runs, the Doctor MUST list other tools' hook entries for each configured host and report whether Hexward's entries come first.
  Check: inspection, in the review of #118.
- **HOOK-11:** When a native tool would write a protected path (RULES-8 and RULES-9), the Hook_Adapter MUST deny it.
  Check: inspection, until the property test `protected_paths_change_only_with_approval` in #122 passes.
- **HOOK-12:** When a native tool would write an opaque file, the Hook_Adapter MUST allow it unless a path rule or protected path forbids it.
  Check: inspection, until the property test `hook_decisions_equal_policy` in #119 passes.
- **HOOK-13:** When a hook call starts the Daemon, the Daemon MUST answer hook decisions once configuration is loaded, without waiting for the startup scan.
  Check: inspection, in the review of #117.
- **HOOK-14:** The Hook_Adapter MUST make decisions that do not depend on which Hexward session, if any, the host's session belongs to, and MUST record the host's session identifier with each decision when the payload carries one.
  Check: inspection, in the review of #117.
- **HOOK-15:** When `hexward init --host <name>` runs again with the same Hexward version on hook configuration it wrote and that has not changed since, the Onboarding MUST leave the file byte-for-byte unchanged ([malefica-boundary](../decisions/malefica-boundary.md)).
  Check: inspection, until the property test `host_installs_preserve_other_tools_hooks` in #120 passes.

## Non-goals

- Enforcement on advisory hosts, where Hexward's tools work but nothing is enforced.
- Making shell command rules a security boundary; the host's sandbox is the boundary.

## Related decisions

- [native-writes](../decisions/native-writes.md)
- [malefica-boundary](../decisions/malefica-boundary.md)
- [protected-paths](../decisions/protected-paths.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/hooks.md).
- 2026-12-22: HOOK-15 makes reinstalling a host leave its file unchanged, and the property Checks name their planned tests, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/hooks.md).
- 2026-12-23: HOOK-4 gives each bound a value or a link, because each requirement should hold one testable behaviour (#227); [the old text](https://github.com/vixygrey/hexward-mcp/blob/03901baf40b7f299c5e03a2c154c1f8a2f1322b8/docs/requirements/hooks.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/hooks.md).
