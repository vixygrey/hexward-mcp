---
status: partly-built
decisions: [logbook]
areas: [anchors, approvals, change-sets, codemods, configuration, context, daemon, diagnostics, evidence-export, freshness, gate-pipeline, grep, hooks, impact, indexing, leases, library, local-only, logbook, map-and-outline, mcp-server, packs, references, review, rules, secret-tokens, stats, store, structural-index, symbol-edits, symbol-grounding, undo, verification, voice, watch]
---

# Correctness Properties

<!-- markdownlint-disable MD013 -->

_A property is a statement that must hold for every valid execution, linking requirements to machine-checked guarantees._

## Property 1: Anchors address duplicate lines exactly

_For any_ file in which many lines are identical and any served subset, every served line resolves from its anchor to exactly its own position, and an anchor whose prefix does not match the served hash at its line is rejected.

**Validates:** ANCHOR-1, ANCHOR-2, ANCHOR-3, ANCHOR-7

## Property 2: Served positions stay true after edits

_For any_ sequence of applied change sets on a file, every served entry `(line, hash)` in every session satisfies `hash == keyed_hash(line content on disk)`, and no applied change set produces a file-changed notice.

**Validates:** ANCHOR-6, CHANGE-6, PIPE-9

## Property 3: Stale edits are rejected or uniquely relocated

_For any_ edit and any external change after serving, the edit is applied only if every contiguous run of target lines still has its served hashes at its position or at exactly one shared offset within the window; otherwise it is rejected and the file equals the externally changed content.

**Validates:** ANCHOR-4, ANCHOR-5, ANCHOR-9

## Property 4: Edits match the line model

_For any_ file and valid change set, the resulting files equal applying the same operations to their lists of lines, and every returned anchor resolves in a follow-up edit.

**Validates:** CHANGE-1, CHANGE-6, SYMEDIT-3

## Property 5: Change sets are all or nothing

_For any_ change set and any injected failure point, including a process crash followed by a restart, either every file, index row, ledger, journal entry, and logbook entry reflects the whole set, or every one equals its prior state, except that a path changed after the crash is left as it is and reported.

**Validates:** CHANGE-2, PIPE-3, PIPE-4, PIPE-5, PIPE-7, PIPE-8

## Property 6: File operations keep the index one to one

_For any_ create on an existing path the change set is rejected; for any delete without the current file token it is rejected; after any applied delete the file's rows are gone; after any move the file keeps its identity, served lines, and symbol rows.

**Validates:** CHANGE-3, CHANGE-4, CHANGE-5

## Property 7: Symbol edits require a current body

_For any_ symbol edit, it applies only if the symbol's body hash equals the hash last served to the session.

**Validates:** SYMEDIT-1, SYMEDIT-2

## Property 8: The pipeline never touches files before apply

_For any_ change set rejected at any gate before apply, the working tree, index, and ledgers are unchanged.

**Validates:** PIPE-1, PIPE-2, PIPE-3, PIPE-6

## Property 9: The index equals a fresh index

_For any_ starting tree, sequence of change sets, and external modifications, after validation the index equals a fresh indexing of the current tree, up to row ids.

**Validates:** INDEX-3, SYMBOL-1, FRESH-1, FRESH-2

## Property 10: Stable keys survive re-indexing

_For any_ file re-indexed after edits that leave some bodies unchanged, those symbols keep their row ids; for any rename recognized by body hash, the row id is kept.

**Validates:** SYMBOL-4, SYMBOL-5

## Property 11: Queries reflect disk

_For any_ external change made before a query, including same-size changes within one timestamp tick, the query's result for that file reflects the current content, and the affected sessions receive a file-changed notice.

**Validates:** FRESH-4, FRESH-7, FRESH-8

## Property 12: Tier classification is total and exclusive

_For any_ generated tree with ignore rules, every non-ignored file is in exactly one tier, opaque files have no hash, and no ignored file is recorded.

**Validates:** INDEX-1, INDEX-2, INDEX-3

## Property 13: Interrupted indexing converges

_For any_ interruption point, the partial index contains only complete per-file units, and resuming yields the same index as an uninterrupted run.

**Validates:** INDEX-4, INDEX-5

## Property 14: Outlines reconstruct the file

_For any_ full-tier file, the outline contains every line outside callable bodies and no line inside them, and replacing each placeholder with its symbol's body reconstructs the original file.

**Validates:** MAP-2, MAP-4

## Property 15: Grounding never invents names

_For any_ index and query, an indexed name returns its locations, and a missing name returns not-in-index with every suggestion drawn from existing symbols.

**Validates:** GROUND-1, GROUND-2, GROUND-4

## Property 16: Reference traversal equals breadth-first search

_For any_ generated reference graph, direction, and depth, `refs` returns the same set as breadth-first search to that depth, every edge carries a resolution, and truncation is reported.

**Validates:** REFS-1, REFS-2, REFS-4

## Property 17: Grep equals a reference scan

_For any_ tree and pattern, `grep` returns exactly the matching lines of non-ignored, non-opaque, non-local-only files, each with a valid anchor.

**Validates:** GREP-1, GREP-2, GREP-3, LOCAL-2

## Property 18: Writer order and migration atomicity

_For any_ interleaving of submitters, writes apply in queue order preserving each submitter's order; _for any_ migration failure point, the store stays at its prior version with unchanged data.

**Validates:** STORE-2, STORE-5, STORE-6

## Property 19: One daemon per repository

_For any_ schedule of concurrent client starts on one repository, exactly one daemon holds the lock, all clients connect to it, and a stale lock is reclaimed.

**Validates:** DAEMON-1, DAEMON-2, DAEMON-3, DAEMON-4

## Property 20: Configuration precedence per key

_For any_ set of layers and packs, each resolved key equals the value from the highest layer that sets it, `explain` names that layer, and an invalid file applies nothing.

**Validates:** CONFIG-1, CONFIG-2, CONFIG-3, CONFIG-4, PACK-1, PACK-5

## Property 21: Envelopes are always well formed

_For any_ tool call, including failing ones, the result validates against the envelope schema, and every error has a code, a cause, and a next action.

**Validates:** MCP-4, MCP-5

## Property 22: Model-facing text has no decoration

_For any_ tool result, description, or hook message, the text contains no emoji, no word from the themed vocabulary in docs/experience.md, no status glyph or mark, and no color codes.

**Validates:** MCP-7

## Property 23: Voices carry the same facts

_For any_ message and fact values, every rendering a voice shows contains every fact of the message, `quiet` shows every message that needs attention, every error rendering contains what, why, and next, and every rendering of an `Acting` message contains no themed word or themed command alias beyond the `true name` label.

**Validates:** VOICE-1, VOICE-2, VOICE-3, VOICE-11

## Property 24: Terminal capabilities are respected

_For any_ combination of `NO_COLOR`, interactivity, reduced motion, and screen-reader mode, the rendered output contains no color codes, animation frames, or glyphs where forbidden.

**Validates:** VOICE-4, VOICE-5, VOICE-6

## Property 25: Library modes agree

_For any_ sequence of operations, client mode and embedded mode return equal results.

**Validates:** LIB-1, LIB-4

## Property 26: Rules equal a reference matcher and block before apply

_For any_ proposed change and rule set, reported violations equal a reference matcher's, a `block` violation leaves files unchanged, and a `warn` violation applies with the warning reported.

**Validates:** RULES-2, RULES-3, RULES-5, RULES-6

## Property 27: Verification outcomes follow mode and scope

_For any_ command results, a blocking failure is reported and keeps or undoes the change according to configuration, an advisory failure is reported only, full-scope commands never run per change, background results reach the session exactly once, and timeouts are reported.

**Validates:** VERIFY-2, VERIFY-3, VERIFY-4, VERIFY-6, VERIFY-11

## Property 28: Undo is exact and never clobbers

_For any_ change set, undo restores prior file contents and the index; if a file changed afterwards, no file is overwritten without a decision, and unattended undo cancels; an undo is rejected wherever an equivalent change set would be; an undo can itself be undone.

**Validates:** UNDO-1, UNDO-2, UNDO-3, UNDO-4, UNDO-6, UNDO-8

## Property 29: Hook decisions equal policy

_For any_ native call and configuration, the hook's decision equals the policy's decision for that call, and an unreachable daemon yields the decision computed from configuration alone.

**Validates:** HOOK-1, HOOK-2, HOOK-3, HOOK-4, HOOK-12, LOCAL-4, LOCAL-6

## Property 30: Approval-required changes never apply unapproved

_For any_ change set requiring approval, nothing is applied without a recorded, unexpired approval whose digest matches, unattended runs deny unless the class is pre-authorized, and every request and decision is logged.

**Validates:** APPROVE-3, APPROVE-4, APPROVE-5, APPROVE-6, APPROVE-7, APPROVE-10

## Property 31: Tokenization round trips

_For any_ text containing secrets and literal token-shaped text, no served output contains a detected secret, served line numbers equal disk line numbers, the same secret maps to the same token within a vault, and an edit made through tokens writes the original bytes.

**Validates:** SECRET-1, SECRET-2, SECRET-4, SECRET-7, SECRET-8, SECRET-9

## Property 32: Unknown tokens are rejected

_For any_ inbound content containing a token-shaped string absent from the session vault, or with an unknown tag or number, the change set is rejected and nothing is written; a token never resolves to a different secret.

**Validates:** SECRET-5, SECRET-10

## Property 33: Local-only files are never served

_For any_ tool call and `privacy.local` configuration, no result contains content, symbols, or signatures from a local-only file, and no change set touching a local-only path applies.

**Validates:** LOCAL-1, LOCAL-3, LOCAL-5

## Property 34: The logbook is complete and tamper-evident

_For any_ run, every required event has exactly one entry, no entry contains source text, a secret, or a plain content hash other than a git blob id, the chain verifies, and any modified or deleted entry at or before the most recent recorded head is detected.

**Validates:** LOG-1, LOG-2, LOG-3, LOG-4, LOG-7, LOG-8

## Property 35: Codemod preview equals apply

_For any_ pattern and rewrite, the applied change set contains exactly the previewed replacements, and any change to a matched file after preview rejects the apply.

**Validates:** CODEMOD-1, CODEMOD-2, CODEMOD-3, CODEMOD-4

## Property 36: Impact equals reference reachability

_For any_ reference graph and change, reported callers equal reachability to the configured depth, public API changes equal a reference signature diff of exported symbols, and affected tests include every test that reaches a changed symbol.

**Validates:** IMPACT-1, IMPACT-3

## Property 37: Reviews are deterministic

_For any_ change set, two reviews produce identical facts, and the facts equal those derived independently from the index delta, journal, and logbook.

**Validates:** REVIEW-1, REVIEW-2

## Property 38: Diagnostics map to real anchors

_For any_ recognized diagnostic output, every mapped diagnostic names an existing file and line, its enclosing symbol, and anchors that resolve for the session.

**Validates:** DIAG-1, DIAG-2

## Property 39: Context fits its budget

_For any_ candidates, scores, and budget, the returned items are the highest-ranked prefix that fits the budget, and the omitted list names every other candidate.

**Validates:** CONTEXT-2, CONTEXT-3, CONTEXT-4

## Property 40: Leases never conflict in enforced mode

_For any_ multi-session schedule in enforced mode, no two sessions hold conflicting leases, no change set touches another session's leased item, expired leases are released, and a session's leases end with it.

**Validates:** LEASE-1, LEASE-2, LEASE-3, LEASE-6

## Property 41: Watch state is a pure fold

_For any_ event sequence and any split of it into render ticks, the display state depends only on the events, equals the state after replaying them into a freshly started view (so scry can reconnect), and shows every pending approval until it is decided or expires.

**Validates:** WATCH-1

## Property 42: Retired

Retired with commit provenance (formerly requirement 37) by [logbook](../decisions/logbook.md). This number is not reused.

## Property 45: Host installs preserve other tools' hooks

_For any_ host configuration containing foreign hook entries, installing Hexward leaves every foreign entry byte-for-byte unchanged, places Hexward's entries ahead of them for each shared event, and reinstalling produces the same file.

**Validates:** HOOK-8

## Property 43: Stats agree with the logbook

_For any_ logbook, recap and stats figures equal the corresponding aggregations of logbook entries, and token savings are labelled estimates.

**Validates:** STATS-1, STATS-2, STATS-5

## Property 44: The evidence export is a faithful projection

_For any_ logbook and starting point, the export equals the logbook entries of the exported kinds after that point, in sequence order, each carrying the entry's sequence number and chain hash, with no source text or secret value in any record.

**Validates:** EVIDENCE-1, EVIDENCE-2, EVIDENCE-4, EVIDENCE-5

## Property 46: Developer decisions need a developer channel

_For any_ approval or undo conflict, no decision is accepted from a non-interactive client or without the matching confirmation code, and the code never appears in a model-facing result, the logbook, the evidence export, or a non-interactive event stream.

**Validates:** UNDO-7, APPROVE-8, APPROVE-9

## Property 47: Protected paths change only with approval

_For any_ change set or native call, a change to `hexward.toml`, a pack file, or a host configuration file applies only with a recorded approval, a change to `.hexward/` or `.git/` never applies, and no configuration lowers either.

**Validates:** RULES-8, RULES-9, HOOK-11

## Property 48: Untrusted configuration neither runs commands nor loosens safety

_For any_ layers and trust records, a declared command runs only when its exact declaration is trusted, and every resolved safety key is at least as strict as the value from defaults and user configuration unless a developer-written layer loosens it.

**Validates:** CONFIG-6, VERIFY-9, VERIFY-10

## Property 49: Served hashes are keyed

_For any_ file and served view, every anchor prefix and file token equals the keyed hash under the repository key, no served value equals the plain hash, and changing the key changes every served hash.

**Validates:** ANCHOR-8

## Property 50: Symbol references round-trip

_For any_ index, every served symbol reference resolves to exactly its symbol, and a short form resolves only when exactly one symbol matches, otherwise listing every candidate.

**Validates:** SYMBOL-8, GROUND-5

## Property 51: Resumed ledgers match disk

_For any_ session label, schedule of disconnects, and external changes within the resume window, a resumed ledger contains only entries whose hashes match disk, and a label held by a live session is never reused.

**Validates:** DAEMON-9, ANCHOR-10

## Property 52: Every reading draws exactly one card

_For any_ session facts, the card table yields exactly one card, the same facts always yield the same card, and the card agrees with the first matching row of the experience guide's table.

**Validates:** STATS-6

## Property 53: Pre-apply checks see every path and refuse before apply

_For any_ change set of line edits, symbol edits, file operations, or an undo, and any outcome of each declared pre-apply check, every check that runs receives exactly the paths the apply step would touch, each with its kind of change, and a check that does not pass leaves files, index, ledgers, and pending approvals unchanged and stops the remaining checks.

**Validates:** PIPE-3, VERIFY-13, VERIFY-14
