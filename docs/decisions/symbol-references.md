---
status: accepted
date: 2026-12-11
area: index
scope: repo
---

# Symbol references

Models name a symbol by the text reference Hexward served for it, `PATH#SCOPE.NAME`, over composing names themselves.
Grounding works because the model copies what it was given.
The cost is references that go stale when code moves, so the error names the closest current ones.

## Decision

- A reference is the repository-relative path, `#`, then the enclosing named scopes and the name joined by `.`, such as `src/billing/invoice.rs#Invoice.apply_discount`.
- A trait or interface implementation is written `Type<Trait>`, and a nonzero ordinal adds `[n]`, such as `Parser.parse[1]`. Each language's mapping lives with its grammar queries.
- Every result that mentions a symbol carries its reference, and the model is told to copy references exactly.
- Tools accept a full reference, or a shorter form when exactly one symbol matches; otherwise a typed error lists every candidate's full reference.
- A moved file or renamed symbol gets a new reference, and keeps its [key](symbol-keys.md).

## Options considered

- **Served text references (chosen):** readable in transcripts and reviews, and never invented.
- **The internal key:** a model can't write a `file_id`.
- **Free-form names, such as `Invoice::apply_discount`:** invite names the model made up.

## Consequences

- Models never need to invent a symbol name.

## History

- 2026-12-11: decided as ADR-0029; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0029-symbol-references.md).
- 2026-12-19: moved from ADR-0029 to this topic file (#214).
