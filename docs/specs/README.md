<!-- markdownlint-disable MD013 -->

# Specs

Hexward's requirements, one spec per file, in the format Muniment's [specs](https://github.com/vixygrey/muniment/blob/main/docs/decisions/specs.md) sets out.
They define Hexward as a Rust library, MCP server, CLI, and host hook adapters, as described in [docs/vision.md](../vision.md), [docs/overview.md](../overview.md), and the decision records in [docs/decisions/](../decisions/).
How each requirement is met is in [docs/design/](../design/README.md), and the work that builds it is in GitHub issues, by [milestone](https://github.com/vixygrey/hexward-mcp/milestones).

Each spec names the capabilities it implements (F01 to F37 in the overview) and the milestone that delivers it.
Milestones M0 to M2 form the Minimum Viable Product (MVP); M3 to M5 complete the Minimum Lovable Product (MLP).
Where a spec spans milestones, individual requirements carry their own milestone tag.

Each requirement is an EARS criterion in sentence case (`When, While, or If …, the <subject> MUST, SHOULD, or MAY …`, or `The <subject> MUST …`) with an ID such as `ANCHOR-4`.
It has a `Test:` naming the test that shows it, or a `Check:` that starts with its method and names the issue whose work shows it: `Check: inspection, in the review of #N.`, or `` Check: inspection, until the property test `name` in #N passes. `` for a property test not yet written in an anchored spec.
All behavior is intended behavior.
Latency and size figures are targets recorded by benchmark gates, not acceptance thresholds, unless a requirement says otherwise.
User-facing wording follows [docs/experience.md](../experience.md).

Terms are defined in [docs/glossary.md](../glossary.md), which also defines each component in its Components section.
Components named in requirements, besides the `CLI`, the Hexward binary, and the Hexward documentation:
`Daemon`, `Session_Manager`, `MCP_Adapter`, `Store`, `Writer_Task`, `Read_Pool`, `Indexer`, `Index_Validator`, `Outliner`, `Grounding_Service`, `Ref_Graph`, `Grep_Engine`, `Ledger`, `Edit_Engine`, `Pipeline`, `Config_Loader`, `Onboarding`, `Doctor`, `Message_Catalogue`, `Library`, `Benchmark_Harness`, `Rules_Engine`, `Verifier`, `Journal`, `Hook_Adapter`, `Approval_Gate`, `Tokenizer`, `Privacy_Guard`, `Logbook`, `Evidence_Exporter`, `Codemod_Engine`, `Impact_Analyzer`, `Reviewer`, `Diagnostics_Mapper`, `Context_Builder`, `Lease_Manager`, `Watch`, `Pack_Manager`, `Stats`.

## Specs

The security-critical specs are anchored: a pull request that touches an anchored spec's `paths` also touches the spec.
They have only `Check:` lines until their capability is built; the pull request that builds part of one turns each `Check:` its tests now satisfy into a `Test:` naming the test.

| Spec | Prefix | Milestone | Requirements | Anchored |
| :--- | :--- | :--- | ---: | :--- |
| [Daemon and sessions](daemon.md) | `DAEMON` | M0 | 11 | no |
| [MCP server and result envelope](mcp-server.md) | `MCP` | M0 | 7 | no |
| [Store and concurrency](store.md) | `STORE` | M0 | 7 | no |
| [Indexing and tiers](indexing.md) | `INDEX` | M0 | 6 | no |
| [Structural index](structural-index.md) | `SYMBOL` | M0 | 8 | no |
| [Freshness](freshness.md) | `FRESH` | M0 | 8 | no |
| [Map and outline](map-and-outline.md) | `MAP` | M0 | 5 | no |
| [Read](read.md) | `READ` | M0 | 4 | no |
| [Symbol grounding](symbol-grounding.md) | `GROUND` | M0 | 5 | no |
| [References](references.md) | `REFS` | M0 | 4 | no |
| [Grep](grep.md) | `GREP` | M0 | 5 | no |
| [Anchors and ledger](anchors.md) | `ANCHOR` | M0 | 10 | no |
| [Change sets](change-sets.md) | `CHANGE` | M0 | 7 | no |
| [Symbol-level edits](symbol-edits.md) | `SYMEDIT` | M0 | 3 | no |
| [Configuration](configuration.md) | `CONFIG` | M0 | 7 | yes |
| [Onboarding and health](onboarding.md) | `ONBOARD` | M0 | 6 | no |
| [Voice and output](voice.md) | `VOICE` | M0 | 11 | no |
| [Library API](library.md) | `LIB` | M0 | 4 | no |
| [Benchmark and testing](benchmark.md) | `BENCH` | all | 6 | no |
| [Packaging](packaging.md) | `PKG` | all | 6 | no |
| [Rules engine](rules.md) | `RULES` | M1 | 9 | no |
| [Gate pipeline](gate-pipeline.md) | `PIPE` | M0 | 9 | yes |
| [Verification commands](verification.md) | `VERIFY` | M1 | 12 | no |
| [Pre-apply checks](pre-apply-checks.md) | `PRECHECK` | M1 | 6 | no |
| [Undo points](undo.md) | `UNDO` | M1 | 8 | no |
| [Host hooks and host setup](hooks.md) | `HOOK` | M1 | 14 | yes |
| [Approvals](approvals.md) | `APPROVE` | M1 | 10 | yes |
| [Secret tokenization](secret-tokens.md) | `SECRET` | M2 | 10 | yes |
| [Local-only files](local-only.md) | `LOCAL` | M2 | 6 | yes |
| [Logbook](logbook.md) | `LOG` | M2 | 8 | yes |
| [Structural codemods](codemods.md) | `CODEMOD` | M3 | 5 | no |
| [Impact and affected tests](impact.md) | `IMPACT` | M3 | 5 | no |
| [Change review](review.md) | `REVIEW` | M3 | 4 | no |
| [Edit-ready diagnostics](diagnostics.md) | `DIAG` | M3 | 4 | no |
| [Budgeted context](context.md) | `CONTEXT` | M3 | 5 | no |
| [Leases](leases.md) | `LEASE` | M4 | 6 | no |
| [Watch](watch.md) | `WATCH` | M4 | 5 | no |
| [Policy packs](packs.md) | `PACK` | M5 | 5 | no |
| [Stats and recaps](stats.md) | `STATS` | M5 | 6 | no |
| [Polish](polish.md) | `POLISH` | M5 | 4 | no |
| [Evidence export](evidence-export.md) | `EVIDENCE` | M2 | 6 | yes |

## Former IDs

Until 2026-12-19 the requirements were numbered sections of one document, `docs/requirements.md`; [its last text](https://github.com/vixygrey/hexward-mcp/blob/4c2aa537cadd31d3230f2a39e0663db8d7659199/docs/requirements.md) is in the history.
Each criterion kept its number: criterion 12.4 is `ANCHOR-4`.

| Former | Now |
| :--- | :--- |
| Requirement 1, criteria 1.1 to 1.11 | [daemon](daemon.md), `DAEMON-1` to `DAEMON-11` |
| Requirement 2, criteria 2.1 to 2.7 | [mcp-server](mcp-server.md), `MCP-1` to `MCP-7` |
| Requirement 3, criteria 3.1 to 3.7 | [store](store.md), `STORE-1` to `STORE-7` |
| Requirement 4, criteria 4.1 to 4.6 | [indexing](indexing.md), `INDEX-1` to `INDEX-6` |
| Requirement 5, criteria 5.1 to 5.8 | [structural-index](structural-index.md), `SYMBOL-1` to `SYMBOL-8` |
| Requirement 6, criteria 6.1 to 6.8 | [freshness](freshness.md), `FRESH-1` to `FRESH-8` |
| Requirement 7, criteria 7.1 to 7.5 | [map-and-outline](map-and-outline.md), `MAP-1` to `MAP-5` |
| Requirement 8, criteria 8.1 to 8.4 | [read](read.md), `READ-1` to `READ-4` |
| Requirement 9, criteria 9.1 to 9.5 | [symbol-grounding](symbol-grounding.md), `GROUND-1` to `GROUND-5` |
| Requirement 10, criteria 10.1 to 10.4 | [references](references.md), `REFS-1` to `REFS-4` |
| Requirement 11, criteria 11.1 to 11.5 | [grep](grep.md), `GREP-1` to `GREP-5` |
| Requirement 12, criteria 12.1 to 12.10 | [anchors](anchors.md), `ANCHOR-1` to `ANCHOR-10` |
| Requirement 13, criteria 13.1 to 13.7 | [change-sets](change-sets.md), `CHANGE-1` to `CHANGE-7` |
| Requirement 14, criteria 14.1 to 14.3 | [symbol-edits](symbol-edits.md), `SYMEDIT-1` to `SYMEDIT-3` |
| Requirement 15, criteria 15.1 to 15.7 | [configuration](configuration.md), `CONFIG-1` to `CONFIG-7` |
| Requirement 16, criteria 16.1 to 16.6 | [onboarding](onboarding.md), `ONBOARD-1` to `ONBOARD-6` |
| Requirement 17, criteria 17.1 to 17.11 | [voice](voice.md), `VOICE-1` to `VOICE-11` |
| Requirement 18, criteria 18.1 to 18.4 | [library](library.md), `LIB-1` to `LIB-4` |
| Requirement 19, criteria 19.1 to 19.6 | [benchmark](benchmark.md), `BENCH-1` to `BENCH-6` |
| Requirement 20, criteria 20.1 to 20.6 | [packaging](packaging.md), `PKG-1` to `PKG-6` |
| Requirement 21, criteria 21.1 to 21.9 | [rules](rules.md), `RULES-1` to `RULES-9` |
| Requirement 22, criteria 22.1 to 22.9 | [gate-pipeline](gate-pipeline.md), `PIPE-1` to `PIPE-9` |
| Requirement 23, criteria 23.1 to 23.11 | [verification](verification.md), `VERIFY-1` to `VERIFY-11` |
| Requirement 23, criteria 23.12 to 23.15 | [pre-apply-checks](pre-apply-checks.md), `PRECHECK-1` to `PRECHECK-4` |
| Requirement 24, criteria 24.1 to 24.8 | [undo](undo.md), `UNDO-1` to `UNDO-8` |
| Requirement 25, criteria 25.1 to 25.14 | [hooks](hooks.md), `HOOK-1` to `HOOK-14` |
| Requirement 26, criteria 26.1 to 26.10 | [approvals](approvals.md), `APPROVE-1` to `APPROVE-10` |
| Requirement 27, criteria 27.1 to 27.10 | [secret-tokens](secret-tokens.md), `SECRET-1` to `SECRET-10` |
| Requirement 28, criteria 28.1 to 28.6 | [local-only](local-only.md), `LOCAL-1` to `LOCAL-6` |
| Requirement 29, criteria 29.1 to 29.8 | [logbook](logbook.md), `LOG-1` to `LOG-8` |
| Requirement 30, criteria 30.1 to 30.5 | [codemods](codemods.md), `CODEMOD-1` to `CODEMOD-5` |
| Requirement 31, criteria 31.1 to 31.5 | [impact](impact.md), `IMPACT-1` to `IMPACT-5` |
| Requirement 32, criteria 32.1 to 32.4 | [review](review.md), `REVIEW-1` to `REVIEW-4` |
| Requirement 33, criteria 33.1 to 33.4 | [diagnostics](diagnostics.md), `DIAG-1` to `DIAG-4` |
| Requirement 34, criteria 34.1 to 34.5 | [context](context.md), `CONTEXT-1` to `CONTEXT-5` |
| Requirement 35, criteria 35.1 to 35.6 | [leases](leases.md), `LEASE-1` to `LEASE-6` |
| Requirement 36, criteria 36.1 to 36.5 | [watch](watch.md), `WATCH-1` to `WATCH-5` |
| Requirement 37 | Commit provenance (F33), retired by [logbook](../decisions/logbook.md) and replaced by [evidence-export](evidence-export.md); no IDs |
| Requirement 38, criteria 38.1 to 38.5 | [packs](packs.md), `PACK-1` to `PACK-5` |
| Requirement 39, criteria 39.1 to 39.6 | [stats](stats.md), `STATS-1` to `STATS-6` |
| Requirement 40, criteria 40.1 to 40.4 | [polish](polish.md), `POLISH-1` to `POLISH-4` |
| Requirement 41, criteria 41.1 to 41.6 | [evidence-export](evidence-export.md), `EVIDENCE-1` to `EVIDENCE-6` |
