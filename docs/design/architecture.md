---
status: partly-built
decisions: [config, daemon, decision-channel, freshness, gate-pipeline, identity, library-and-mcp-server, line-anchors, logbook, malefica-boundary, name, native-writes, no-model-calls, project-trust, protected-paths, secret-tokens, symbol-keys, symbol-references, tree-sitter-first, undo]
areas: [daemon]
---

# Architecture

<!-- markdownlint-disable MD013 -->

## Overview

This design implements the [requirements](../requirements/README.md).
Intent and rationale live in [docs/vision.md](../vision.md), [docs/overview.md](../overview.md), and the decision records in [docs/decisions/](../decisions/), which this document cites as ADR-NNNN.
User-facing behavior follows [docs/experience.md](../experience.md).

Hexward is one Rust binary built from a Cargo workspace (Rust 2024 edition; the release it builds with pinned in `rust-toolchain.toml`, and the oldest supported release in `Cargo.toml`'s `rust-version`), on the Tokio runtime.
A per-repository daemon owns all state; every interface (MCP, hooks, CLI, watch, library client) is a thin client over local IPC.
Property tests use `proptest`; benchmarks use `criterion`.

### Key decisions

1. Library and MCP server, not a harness ([library-and-mcp-server](../decisions/library-and-mcp-server.md)).
2. `LINE:HASH` anchors with ledger remapping ([line-anchors](../decisions/line-anchors.md)).
3. Stable symbol keys, re-index by diff ([symbol-keys](../decisions/symbol-keys.md)).
4. One daemon per repository; one writer, pooled readers ([daemon](../decisions/daemon.md)).
5. Verify on read, hashing racy files ([freshness](../decisions/freshness.md)).
6. One gate pipeline with a single commit point ([gate-pipeline](../decisions/gate-pipeline.md)), with a pre-apply check step for declared commands ([malefica-boundary](../decisions/malefica-boundary.md)).
7. Enforcement on native tools through host hooks ([native-writes](../decisions/native-writes.md)).
8. Reversible per-session secret tokenization ([secret-tokens](../decisions/secret-tokens.md)).
9. Journal-based undo; the index is re-derived ([undo](../decisions/undo.md)).
10. Tree-sitter first, references labelled by resolution ([tree-sitter-first](../decisions/tree-sitter-first.md)).
11. No model calls, no network client ([no-model-calls](../decisions/no-model-calls.md)).
12. Hash-chained operational logbook with an evidence export for provenance tools ([logbook](../decisions/logbook.md)).
13. A full occult identity for people, a plain register and plain identifiers for models and tools ([identity](../decisions/identity.md)), with plain command names first and plain text wherever a person must act ([identity](../decisions/identity.md)).
14. TOML-only configuration ([config](../decisions/config.md)).
15. Separate jobs from Malefica, meeting only at the evidence export, hook coexistence, and pre-apply checks ([malefica-boundary](../decisions/malefica-boundary.md)).
16. Developer decisions on a channel the agent cannot drive ([decision-channel](../decisions/decision-channel.md)).
17. Protected paths for Hexward's and the host's configuration ([protected-paths](../decisions/protected-paths.md)).
18. Project trust before declared commands run, and a safety floor ([project-trust](../decisions/project-trust.md)).
19. Crash recovery from the apply journal ([undo](../decisions/undo.md)).
20. Symbols named by served text references ([symbol-references](../decisions/symbol-references.md)).
21. The project is named Hexward ([name](../decisions/name.md)).

## Architecture

### Workspace layout

| Crate | Responsibility | First milestone |
| :--- | :--- | :--- |
| `hexward-store` | SQLite store, Writer_Task, Read_Pool, migrations | M0 |
| `hexward-index` | Walker, tiers, grammars, symbols, references, Outliner, Grounding_Service, Ref_Graph, Index_Validator | M0 |
| `hexward-search` | Grep_Engine | M0 |
| `hexward-edit` | Ledger, anchors, Edit_Engine, Pipeline and the `Gate` and `ApplyObserver` traits, apply journal, Journal (undo) | M0, M1 |
| `hexward-config` | Config_Loader, schemas, `explain` | M0 |
| `hexward-voice` | Message_Catalogue, renderers, themes, terminal capability detection | M0, M5 |
| `hexward-daemon` | Daemon, Session_Manager, IPC server, event bus, and `Engine`, which composes the other crates | M0 |
| `hexward-protocol` | IPC request and response types, tool schemas, envelope | M0 |
| `hexward-mcp` | MCP_Adapter on `rmcp` | M0 |
| `hexward-rules` | Rules_Engine, Verifier, Pack_Manager | M1, M5 |
| `hexward-hooks` | Hook_Adapter per host | M1 |
| `hexward-approvals` | Approval_Gate, confirmation codes | M1 |
| `hexward-privacy` | Tokenizer, Privacy_Guard | M2 |
| `hexward-logbook` | Logbook, chain heads, Evidence_Exporter | M2 |
| `hexward-insight` | Codemod_Engine, Impact_Analyzer, Reviewer, Diagnostics_Mapper, Context_Builder | M3 |
| `hexward-leases` | Lease_Manager | M4 |
| `hexward-tui` | Watch | M4 |
| `hexward-stats` | Stats | M5 |
| `hexward` | Public library facade: client and embedded modes | M0 |
| `hexward-cli` | The `hexward` binary and all subcommands under their plain names with themed aliases, parsed with `clap` | M0 |
| `hexward-bench` | Fixture corpus, task suite runner, criterion benches, test-support generators | M0 |
| `xtask` | Development checks run by `cargo xtask check`: spec traceability, crate milestone order, and internal links; never shipped | tooling |

Crates depend downward.
`hexward-store`, `hexward-protocol`, and `hexward-voice` depend on no feature crate.

Later features plug in through traits defined in earlier crates, so no feature crate needs a later one:

- `hexward-edit` defines `Gate` (checks before apply) and `ApplyObserver` (work after the apply transaction commits, such as logbook appends). The Pipeline runs whatever gates and observers it is given, in the fixed order of [gate-pipeline](../decisions/gate-pipeline.md).
- `hexward-daemon` defines `SessionState`, a per-session extension slot with a session-end callback (DAEMON-6 and DAEMON-8), and `ResponseFilter`, which the Tokenizer uses to rewrite outgoing text.
- `Engine` in `hexward-daemon` composes the crates: it registers each crate's gates, observers, session state, and filters.

The composition crates (`hexward-daemon`, `hexward`, `hexward-cli`, and `hexward-bench`) are the only crates that may depend on crates first delivered in later milestones.
Those crates exist as stubs from M0 that register nothing until their milestone, so interfaces compile early.
Each crate records its first milestone and whether it is a composition crate in `[package.metadata.hexward]` (`milestone = "M<n>"` and `composition = true|false`); `xtask` records `tooling = true`.
`cargo xtask check` fails if any other crate depends on a crate first delivered in a later milestone, or if the metadata and this table disagree.

### Process view

```mermaid
flowchart LR
    subgraph Host[Agent host]
        M[Model and loop]
        NT[Native tools]
    end
    M -- MCP over stdio --> A[hexward mcp]
    NT -- pre-tool hook --> H[hexward hook]
    A -- IPC --> D[hexward daemon]
    H -- IPC --> D
    C[hexward CLI] -- IPC --> D
    W[hexward watch] -- IPC + event subscription --> D
    L[Library client mode] -- IPC --> D
    D --> S[(.hexward/state.db)]
    D --> J[.hexward/journal/]
    D --> T[Working tree]
```

### Edit sequence

```mermaid
sequenceDiagram
    participant M as Model (via host)
    participant A as hexward mcp
    participant D as Daemon
    participant P as Pipeline
    participant G as Approval_Gate
    participant FS as Working tree

    M->>A: edit(change_set)
    A->>D: Request::Edit
    D->>P: run(change_set, session)
    P->>P: resolve anchors, stale check
    P->>P: lease check (M4), detokenize (M2)
    P->>P: rules on proposed content (M1)
    P->>P: pre-apply checks with resolved paths (M1)
    alt approval required
        P->>G: request
        G-->>P: approved / denied / pending
    end
    P->>FS: apply via temp files + rename (commit point)
    P->>D: index, ledger remap, journal, logbook (one transaction)
    P->>P: verify (M1), annotate (M3)
    D-->>A: Envelope { status, payload, notices, hint }
    A-->>M: tool result
```
