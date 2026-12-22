---
status: partly-built
decisions: []
areas: []
---

# Testing Strategy

<!-- markdownlint-disable MD013 -->

- **Property tests:** every property below is mandatory, implemented once with `proptest` (at least 256 cases, shrinking on), and tagged with its number. Generators live in `hexward-bench` test-support: source trees in several languages with many duplicate lines, ignore rules, edit sequences with injected external changes and failure points, configuration layers, rule sets, secret-bearing text, event streams, and multi-session schedules.
- **Example and edge tests** cover command wiring, message rendering snapshots in every voice, and single fault conditions.
- **Integration tests** run real daemons against real git repositories, real `hexward mcp` sessions driven by a scripted MCP client, real hook payloads recorded from supported hosts, and verification commands with timeouts.
- **Smoke tests** check that the binary has no network client or model code, that grammars are statically linked, and that it runs in a clean container.
- **Task suite** runs per milestone gate on a reference machine.
- **CI matrix:** Linux from M0, Windows from M5.
- **Spec checks:** CI runs `cargo xtask check` (requirement-to-task, property-to-task, and capability-to-requirement coverage, reference validity, task group and crate milestone order, internal links, and the Markdown lint, which runs rumdl) on every change.
