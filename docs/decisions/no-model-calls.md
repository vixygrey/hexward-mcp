---
status: accepted
date: 2026-12-10
area: scope
scope: repo
---

# No model calls

Hexward contains no model client and no inference code, and every decision it makes is deterministic, over a local model for routing and summaries.
Where judgment is needed, it supplies facts for the host's model or the developer to judge.
The cost is that features needing judgment become structured facts, such as impact and review.

## Decision

- Hexward has no model client, no inference code, and no network client for either.
- Every decision Hexward makes is deterministic and reproducible.

## Options considered

- **No model calls (chosen):** no weights, keys, or network, and every output testable.
- **A local reflex model and reasoning calls:** latency, cost, weights to manage, and another way to be wrong, beside a host that already has a capable model.

## Consequences

- Every output can be checked with property tests.

## History

- 2026-12-10: decided as ADR-0011; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0011-no-model-calls.md).
- 2026-12-19: moved from ADR-0011 to this topic file (#214).
