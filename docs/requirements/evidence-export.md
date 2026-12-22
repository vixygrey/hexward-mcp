---
area: evidence-export
paths: [crates/hexward-logbook/src/evidence_exporter.rs, crates/hexward-logbook/src/evidence_exporter/**]
anchored: true
---

# Evidence export

## Purpose

As a Developer using a provenance tool, I want Hexward's record of what happened available in a stable format, so that the tool can include it in its own evidence.

**Capabilities:** F37

**Milestone:** M2

## Requirements

- **EVIDENCE-1:** WHEN the Developer or a tool runs `hexward evidence export`, THE Evidence_Exporter MUST write logbook entries of the kinds change set applied, undo, rule result, approval request and decision, verification result, and hook decision as JSON Lines matching a published, versioned schema ([logbook](../decisions/logbook.md)).
  Check: the test for Property 44.
- **EVIDENCE-2:** EACH exported record MUST include its logbook sequence number and chain hash.
  Check: the test for Property 44.
- **EVIDENCE-3:** EACH change set record MUST include the paths, git blob ids before and after, the anchors used with their freshness result (`fresh` or `relocated`), rule results, approval ids, the undo point id, and the session label.
  Check: review of task 18.4.
- **EVIDENCE-4:** THE Evidence_Exporter MUST accept a starting sequence number or time, and WHEN `--follow` is given, MUST keep streaming new records as they are appended.
  Check: the test for Property 44.
- **EVIDENCE-5:** THE Evidence_Exporter MUST NOT export source text or secret values.
  Check: the test for Property 44.
- **EVIDENCE-6:** THE Evidence_Exporter MUST change the record schema only with a schema version change documented in the repository.
  Check: review of task 18.4.

## Non-goals

- Compliance claims, receipts, or evidence of its own; that is Malefica's job.
- A code dependency on any provenance tool.

## Related decisions

- [logbook](../decisions/logbook.md)
- [malefica-boundary](../decisions/malefica-boundary.md)

## History

- 2026-12-19: first recorded (#214).
