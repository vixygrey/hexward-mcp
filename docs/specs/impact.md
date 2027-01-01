---
spec: impact
paths: [crates/hexward-insight/**]
anchored: false
---

# Impact and affected tests

## Purpose

As a Developer, I want to know what a change touches and to run only the tests that matter, so that the agent's loop stays fast.

**Capabilities:** F27

**Milestone:** M3

## Requirements

- **IMPACT-1:** When the agent calls `impact` with a change set or a list of symbols, the Impact_Analyzer MUST return the changed symbols, their callers to a configured depth (default 3) with resolution labels, exported symbols whose signatures change, and affected tests.
  Test: `impact_equals_reference_reachability`
- **IMPACT-2:** The Impact_Analyzer MUST identify tests by configured test path patterns and test attributes recognized by the grammar.
  Check: inspection, in the review of #144.
- **IMPACT-3:** The Impact_Analyzer MUST treat as affected every test that reaches a changed symbol through references of any resolution at any depth, every test whose file matches a configured naming convention for a changed file, and every test that imported coverage data maps to a changed file.
  Test: `impact_equals_reference_reachability`
- **IMPACT-4:** If the project declares a test selection template, the Verifier MUST run only affected tests for change-scoped verification, and the full suite for full-scope verification.
  Check: inspection, in the review of #145.
- **IMPACT-5:** If no test selection template is declared, the Verifier MUST run the full declared command.
  Check: inspection, in the review of #145.

## Non-goals

- The smallest possible test selection; a test reached through a reference of any resolution counts as affected.

## Related decisions

- [tree-sitter-first](../decisions/tree-sitter-first.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, and IMPACT-4 opens in the EARS form, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/impact.md).
- 2026-12-22: the property Checks name their planned property tests instead of design property numbers, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/impact.md).
- 2026-12-23: IMPACT-3 lists what counts as affected; and IMPACT-1 gives each bound a value or a link, because each requirement should hold one testable behaviour (#227); [the old text](https://github.com/vixygrey/hexward-mcp/blob/03901baf40b7f299c5e03a2c154c1f8a2f1322b8/docs/requirements/impact.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/impact.md).
