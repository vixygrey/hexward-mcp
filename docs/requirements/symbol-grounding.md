---
area: symbol-grounding
paths: [crates/hexward-index/**]
anchored: false
---

# Symbol grounding

## Purpose

As a Developer, I want invented names caught, so that the agent stops referring to code that doesn't exist.

**Capabilities:** F08

**Milestone:** M0

## Requirements

- **GROUND-1:** WHEN the agent calls `find_symbol` with a name present in the index, THE Grounding_Service MUST return each match's key, kind, location, and signature.
  Check: the test for Property 15.
- **GROUND-2:** WHEN the name is not present, THE Grounding_Service MUST report that it is not in the index and return up to five closest existing names, ranked exact, case-insensitive, then by edit distance.
  Check: the test for Property 15.
- **GROUND-3:** WHERE content-tier files exist that could contain the name, THE Grounding_Service MUST include a hint to use `grep` instead of asserting the symbol does not exist.
  Check: review of task 5.4.
- **GROUND-4:** THE Grounding_Service MUST return suggestions drawn only from existing symbols.
  Check: the test for Property 15.
- **GROUND-5:** WHEN a tool receives a symbol reference without its path, or only a name, THE Grounding_Service MUST resolve it if exactly one symbol matches, and otherwise return a typed error listing every candidate's full reference.
  Check: the test for Property 50.

## Non-goals

- Grounding names in dependencies outside the repository.
- Choosing between several matching symbols on the agent's behalf.

## Related decisions

- [symbol-references](../decisions/symbol-references.md)

## History

- 2026-12-19: first recorded (#214).
