---
status: accepted
date: 2026-12-10
area: index
scope: repo
---

# Tree-sitter first

Hexward indexes with tree-sitter grammars linked into the binary, and labels every reference with how exactly it was resolved, over requiring language servers.
It works on any repository the moment it is installed.
The cost is approximate references, and a C toolchain to build Hexward.

## Decision

- The core grammars are Rust, Python, TypeScript and TSX, JavaScript, Go, Java, C, C++, C#, Ruby, PHP, Bash, TOML, JSON, YAML, and Markdown.
- Files without a grammar are still hashed, served with anchors, searchable, and editable; binary and oversized files are tracked by path.
- Every reference is labelled `exact`, `name_match`, or `unresolved`.
- Language-server enrichment is a candidate after the MLP, adopted only if the benchmark shows it matters.

## Options considered

- **Tree-sitter first (chosen):** no setup, instant, and honest about precision.
- **Language servers:** installed per language, slow to start, and uneven.

## Consequences

- Running Hexward needs no toolchain.

## History

- 2026-12-10: decided as ADR-0010; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0010-tree-sitter-first.md).
- 2026-12-19: moved from ADR-0010 to this topic file (#214).
