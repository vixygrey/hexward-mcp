---
spec: symbol-grounding
paths: [crates/hexward-index/**]
anchored: false
---

# Symbol grounding

## Purpose

As a Developer, I want invented names caught, so that the agent stops referring to code that doesn't exist.

**Capabilities:** F08

**Milestone:** M0

## Requirements

- **GROUND-1:** When the agent calls `find_symbol` with a name present in the index, the Grounding_Service MUST return each match's key, kind, location, and signature.
  Test: `grounding_never_invents_names`
- **GROUND-2:** When the name is not present, the Grounding_Service MUST report that it is not in the index and return up to five closest existing names, ranked exact, case-insensitive, then by edit distance.
  Test: `grounding_never_invents_names`
- **GROUND-3:** If content-tier files exist that could contain the name, the Grounding_Service MUST include a hint to use `grep` instead of asserting the symbol does not exist.
  Check: inspection, in the review of #53.
- **GROUND-4:** The Grounding_Service MUST return suggestions drawn only from existing symbols.
  Test: `grounding_never_invents_names`
- **GROUND-5:** When a tool receives a symbol reference without its path, or only a name, the Grounding_Service MUST resolve it if exactly one symbol matches, and otherwise return a typed error listing every candidate's full reference.
  Test: `symbol_references_round_trip`

## Non-goals

- Grounding names in dependencies outside the repository.
- Choosing between several matching symbols on the agent's behalf.

## Related decisions

- [symbol-references](../decisions/symbol-references.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, and GROUND-3 opens in the EARS form, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/symbol-grounding.md).
- 2026-12-22: the property Checks name their planned property tests instead of design property numbers, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/symbol-grounding.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/symbol-grounding.md).
