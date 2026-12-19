---
status: accepted
date: 2026-12-10
area: index
scope: repo
---

# Symbol keys

Every symbol has a stable key, `(file_id, kind, qualified_path, ordinal)`, and re-indexing a file updates its rows by diff, over replacing them on every save.
Leases, review baselines, and references keep their target across edits.
The cost is that the index equals a fresh index only up to row ids.

## Decision

- `qualified_path` is the nesting path from the grammar, such as `impl Invoice / fn total`; `ordinal` separates overloads and duplicate names in one scope.
- Re-indexing upserts by key: matched rows keep their id, unmatched old rows are deleted, and new ones inserted.
- A deleted and an inserted symbol with the same body hash in one re-index is a rename, and keeps its id.
- A moved file keeps its `file_id`, and its symbols keep their ids.
- References store the target name and an optional resolved symbol id, so unresolved and external targets are kept.

## Options considered

- **Stable keys, updated by diff (chosen):** anything that refers to a symbol survives an edit that doesn't change it.
- **Replace a file's rows on every re-index:** symbol ids change on every save.

## Consequences

- Leases, impact baselines, and review diffs can refer to symbols across edits.

## History

- 2026-12-10: decided as ADR-0003; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0003-stable-symbol-keys.md).
- 2026-12-19: moved from ADR-0003 to this topic file (#214).
