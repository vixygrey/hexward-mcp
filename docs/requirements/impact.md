---
area: impact
paths: [crates/hexward-insight/**]
anchored: false
---

# Impact and affected tests

## Purpose

As a Developer, I want to know what a change touches and to run only the tests that matter, so that the agent's loop stays fast.

**Capabilities:** F27

**Milestone:** M3

## Requirements

- **IMPACT-1:** WHEN the agent calls `impact` with a change set or a list of symbols, THE Impact_Analyzer MUST return the changed symbols, their callers to a configured depth with resolution labels, exported symbols whose signatures change, and affected tests.
  Check: the test for Property 36.
- **IMPACT-2:** THE Impact_Analyzer MUST identify tests by configured test path patterns and test attributes recognized by the grammar.
  Check: review of task 21.1.
- **IMPACT-3:** THE Impact_Analyzer MUST treat a test as affected when it reaches a changed symbol through references of any resolution, when its file matches a configured naming convention for a changed file, or when imported coverage data maps it to a changed file.
  Check: the test for Property 36.
- **IMPACT-4:** WHERE the project declares a test selection template, THE Verifier MUST run only affected tests for change-scoped verification, and the full suite for full-scope verification.
  Check: review of task 21.2.
- **IMPACT-5:** IF no test selection template is declared, THEN THE Verifier MUST run the full declared command.
  Check: review of task 21.2.

## Non-goals

- The smallest possible test selection; a test reached through a reference of any resolution counts as affected.

## Related decisions

- [tree-sitter-first](../decisions/tree-sitter-first.md)

## History

- 2026-12-19: first recorded (#214).
