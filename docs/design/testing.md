---
status: partly-built
decisions: []
specs: [anchors, approvals, change-sets, codemods, configuration, context, daemon, diagnostics, evidence-export, freshness, gate-pipeline, grep, hooks, impact, indexing, leases, library, local-only, logbook, map-and-outline, mcp-server, packs, pre-apply-checks, references, review, rules, secret-tokens, stats, store, structural-index, symbol-edits, symbol-grounding, undo, verification, voice, watch]
---

# Testing Strategy

<!-- markdownlint-disable MD013 -->

- **Property tests:** every property test the specs name is mandatory, implemented once with `proptest` (at least 256 cases, shrinking on), and named as its requirements name it. Generators live in `hexward-bench` test-support: source trees in several languages with many duplicate lines, ignore rules, edit sequences with injected external changes and failure points, configuration layers, rule sets, secret-bearing text, event streams, and multi-session schedules.
- **Example and edge tests** cover command wiring, message rendering snapshots in every voice, and single fault conditions.
- **Integration tests** run real daemons against real git repositories, real `hexward mcp` sessions driven by a scripted MCP client, real hook payloads recorded from supported hosts, and verification commands with timeouts.
- **Smoke tests** check that the binary has no network client or model code, that grammars are statically linked, and that it runs in a clean container.
- **Task suite** runs per milestone gate on a reference machine.
- **CI matrix:** Linux from M0, Windows from M5.
- **Spec checks:** CI runs `cargo xtask check` (requirement-to-test-or-issue and capability-to-requirement coverage, one issue per planned property test, reference validity, crate milestone order, internal links, and the Markdown lint, which runs rumdl) on every change.

## Property tests

A [requirement](../specs/README.md) that must hold for every valid execution, not only for chosen examples, is shown by a property test.
Each property test has one issue, whose Requirements field lists the requirements it shows.
Those requirements name the test in their `Test:` line; in an anchored spec, they name it with its issue in their `Check:` line until the test exists, and `cargo xtask check specs` checks that every such `Check:` names the same issue for it.
