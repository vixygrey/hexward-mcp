<!-- markdownlint-disable MD013 -->

# ADR-0034: Hexward and Malefica have separate jobs, and meet at the evidence export, hook coexistence, and pre-apply checks

**Status:** Accepted (supersedes [ADR-0017](0017-compass-and-truenorth-boundary.md); amends [ADR-0006](0006-gate-pipeline.md) with a new pipeline step, and [ADR-0031](0031-plain-where-it-matters.md) on where Malefica keeps the shared rules)
**Date:** 2026-12-18, in UTC
**Refs:** [issue #176](https://github.com/vixygrey/hexward-mcp/issues/176), [ADR-0022](0022-project-trust.md), [ADR-0025](0025-native-write-policy.md), Malefica [ADR-0001](https://github.com/vixygrey/malefica-mcp/blob/main/docs/decisions/0001-verification-and-provenance-layer.md) and [ADR-0005](https://github.com/vixygrey/malefica-mcp/blob/main/docs/decisions/0005-identity.md)

## Context

ADR-0017 set the boundary between Hexward and TrueNorth MCP.
TrueNorth is archived at its 2.0.1 release, and its work continues as [Malefica](https://github.com/vixygrey/malefica-mcp), a verification and provenance layer for agent-written code by the same author (Malefica ADR-0001).
Malefica takes over the contract that ADR-0017 gave TrueNorth.
The jobs, the evidence export, and the hook coexistence rules carry over unchanged.

One part of the contract does not work as written.
Malefica refuses an edit to implementation code until a test that covers it has been seen failing, and it checks edits through the host's native-edit hooks.
Hexward's hook denies native edits by default and routes them through its MCP `edit` tool (ADR-0025), so with both installed, Malefica's edit check never runs.
ADR-0017 allowed a host that supports hooks on MCP tools to let TrueNorth check Hexward's `edit` calls directly, but an `edit` call does not carry every path it touches:

- line edits and file operations name their paths;
- symbol edits name a symbol key, which only the `Resolve` gate turns into a path;
- a codemod apply names a preview id, so its paths are not in the call at all;
- an undo names an undo point.

Two ways to close the gap were considered (see Alternatives considered).

Malefica's own records also differ from ADR-0031 in one detail: Malefica keeps the identity rules it shares with Hexward in its `AGENTS.md` (Malefica ADR-0005), not in a `CONVENTIONS.md`.

## Decision

### Separate jobs

- **Hexward helps the agent read and change code correctly:** structural grounding, anchored edits, change sets and undo, content rules, approvals, secret tokenization, local-only files, codemods, impact analysis, leases, and the watch view.
- **Malefica proves what happened:** verification evidence it observed itself, tamper checks, and evidence tied to commits and pull requests.
- Hexward does not produce receipts, commit trailers, pull-request checks, or compliance claims.
- Malefica does not index code or edit files on the agent's behalf.

### Feedback and evidence

Hexward's verification commands give the agent **feedback**: fast runs after each change, affected tests only, and diagnostics mapped to editable lines.
Malefica's verification is **evidence**: committed commands whose results it observed and bound to commits.
A project using both declares its feedback commands in `hexward.toml` and its evidence commands in Malefica's configuration, and may use the same commands in both.

### The contract

The projects meet in exactly three places, each documented and versioned:

1. **The evidence export** (ADR-0027, Requirement 41), as in ADR-0017.
2. **Hook coexistence** on shared hosts, as in ADR-0017:
   - Each tool installs its own hook entries; neither installs or edits the other's.
   - `hexward init --host` keeps other tools' entries byte-for-byte and adds Hexward's entries ahead of them for the same events. Hexward goes first because its hook redirects native edits to its MCP tool, and checks that follow should see the calls that remain.
   - Each hook returns only its own decision. Where a host combines several decisions, deny takes precedence over ask, and ask over allow. Some hosts run matching hooks concurrently; there, ordering has no effect and only this precedence applies.
   - `hexward doctor` lists other tools' hook entries per host and reports whether Hexward's entries come first.
3. **Pre-apply checks**, new here:
   - A project may declare pre-apply checks in `hexward.toml`, each a `[[pre_apply]]` entry with a name, a command, and a timeout (default 10 seconds).
   - The Pipeline gains a pre-apply check step between rules and approval, so the order is resolve, stale check, lease check, privacy check, rules, pre-apply check, approval, apply, verify, annotate. It runs for every change set: edits, codemod applies, and undos.
   - Each check runs in the repository root with the developer's environment, as verification commands do, and receives on standard input one JSON document: a schema version, the session label, the source of the change set (`edit`, `codemod`, or `undo`), and every repository-relative path the change set touches once resolved, each with its kind of change (`modify`, `create`, `delete`, or `move` with its source path). The document carries no file content.
   - Exit status zero passes. Any other status, termination by a signal, a timeout, a command that cannot start, or a check the developer has not trusted rejects the change set before approval and apply, naming the check and returning its output, trimmed to the configured size, to the agent. Checks run in declaration order, and the first rejection stops the rest.
   - Pre-apply checks are declared commands under project trust (ADR-0022). Unlike verification commands, an untrusted check is not skipped: it rejects every change set until the developer trusts it, because skipping it would turn off the protection it declares.
   - The input schema is versioned like the evidence export: it is published under `docs/schemas/pre-apply-v<N>.json` when M1 ships and changes only with a version change documented in the repository. Changing it is a contract change, recorded in a new ADR and coordinated with Malefica.

The pre-apply check is a general step, not a Malefica feature: Hexward does not know what a check does, and any tool can be declared as one.
Malefica uses it to run its edit check on edits made through Hexward.

### No code dependency

Neither project links, bundles, or requires the other.
Hexward is complete on its own, and its MCP server is built on the official Rust SDK (`rmcp`).
Using Malefica while developing Hexward is a development-workflow choice.

### Shared identity rules

Malefica keeps the identity rules it shares with Hexward in its `AGENTS.md`, as Hexward does.
This amends ADR-0031, which placed Malefica's copy in a `CONVENTIONS.md`; the rules themselves do not change.

## Consequences

- With both installed, an agent changes implementation code through Hexward only after Malefica's edit check allows it, whichever kind of edit it makes, and on every host, including hosts without hooks on MCP tools.
- Hexward stays unaware of Malefica: a pre-apply check is a trusted project command with a published input, the same kind of boundary as the evidence export.
- Each change set pays the cost of starting every declared check, before any approval is requested. Projects without checks pay nothing. The cost is a target for the M1 benchmark gate to measure, not a measured figure.
- A check that always fails blocks every change until it is fixed or the developer removes it, and a check that hangs rejects each change set when its timeout fires. Hexward reports which check refused and why, so the cause is visible.
- `hexward.toml` is a protected path (ADR-0021), so an agent cannot remove or change a check without the developer's approval.
- An untrusted check blocks every change set after a clone until the developer runs `hexward trust`. That is stricter than verification commands, which are skipped, and it is the safe direction: a committed file can still not run a command without the developer's agreement (ADR-0022).
- Undos pass through the checks too, so a check can refuse an undo. Malefica's check is expected to allow restoring content, but that is Malefica's decision; `hexward undo` reports the refusal like any other.
- A pre-apply check runs with the developer's privileges and could write files before Hexward's commit point. Hexward gives it no content and writes nothing before apply itself, but cannot stop a trusted command from writing; the threat model states this next to verification commands.
- Edits made through Hexward still reach provenance tools through the evidence export. Malefica may read the export as well, to record Hexward edits where no check was declared.

## Alternatives considered

- **A documented paths field in every `edit` call:** every call, including symbol edits, codemod applies, and undos, would list the paths it may touch, Hexward would reject a call whose resolved paths differ, and Malefica's hook would read the field. It needs no new pipeline step, but it works only on hosts that support hooks on MCP tools, and it makes the model list paths it would not otherwise need, which costs tokens on every call and invites rejected edits when the list is wrong.
- **Keep ADR-0017 as written:** leaves Malefica's edit check silently off whenever Hexward is installed, which is the gap this record closes.
- **A Malefica-specific integration in Hexward:** would give Hexward a code dependency on Malefica, which both projects rule out.
