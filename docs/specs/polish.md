---
spec: polish
paths: [crates/hexward-voice/**, crates/hexward-cli/**]
anchored: false
---

# Polish

## Purpose

As a Developer, I want Hexward to feel finished on every platform.

**Capabilities:** F36

**Milestone:** M5

## Requirements

- **POLISH-1:** The CLI MUST ship the `yozakura`, `higanbana`, `carmilla`, `belladonna`, `bloodmoon`, `nosferatu`, `bone`, and `mono` themes [of the experience guide](../experience.md#5-visual-identity) in light and dark variants, selectable in user config.
  Check: inspection, in the review of #170.
- **POLISH-2:** The CLI MUST generate shell completions for bash, zsh, fish, and PowerShell, and man pages for every command, each led by the command's plain name and listing its themed alias.
  Check: inspection, in the review of #171.
- **POLISH-3:** The Hexward binary MUST run on Windows, with the Daemon reachable over a named pipe restricted to the current user.
  Check: inspection, in the review of #172.
- **POLISH-4:** The Benchmark_Harness MUST run integration tests on Windows in continuous integration.
  Check: inspection, in the review of #172.

## Non-goals

- Themes that change a fact or any model-facing text.

## Related decisions

- [identity](../decisions/identity.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/polish.md).
- 2026-12-23: POLISH-1 gives each bound a value or a link, because each requirement should hold one testable behaviour (#227); [the old text](https://github.com/vixygrey/hexward-mcp/blob/03901baf40b7f299c5e03a2c154c1f8a2f1322b8/docs/requirements/polish.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/polish.md).
