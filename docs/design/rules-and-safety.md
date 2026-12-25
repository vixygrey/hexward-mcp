---
status: planned
decisions: [decision-channel, logbook, malefica-boundary, native-writes, secret-tokens, undo]
areas: [approvals, codemods, context, diagnostics, evidence-export, hooks, impact, leases, local-only, logbook, packs, pre-apply-checks, rules, secret-tokens, stats, undo, verification, watch]
---

# Rules, safety, and insight components

> **Target design, not built:** #99.

<!-- markdownlint-disable MD013 -->

## Rules_Engine (`hexward-rules`, [rules](../requirements/rules.md))

```rust
pub enum Rule {
    Path { id: RuleId, glob: Glob, action: PathAction, severity: Severity },
    Pattern { id: RuleId, lang: LangId, pattern: String, paths: Vec<Glob>, message: String, severity: Severity },
    Dependency { id: RuleId, manifest: ManifestKind, action: DepAction, allow: Vec<String>, severity: Severity },
    RewriteLimit { id: RuleId, max_fraction: f32, max_lines: u32, min_file_lines: u32, severity: Severity },
    Command { id: RuleId, pattern: CommandPattern, decision: HookDecision },
}
pub enum Severity { Block, Approve, Warn }
```

- Pattern rules use `ast-grep-core` patterns over tree-sitter trees of the proposed content; matches are reported with anchors in the proposed file.
- Dependency rules diff recognized manifests (`Cargo.toml`, `package.json`, `pyproject.toml`, `go.mod`, and others) between current and proposed content.
- Command patterns tokenize shell commands with a POSIX-style lexer and match program names and arguments; the documentation states this is best-effort ([native-writes](../decisions/native-writes.md)).

## Verifier (`hexward-rules`, [verification](../requirements/verification.md), IMPACT-4, DIAG-3)

> **Target design, not built:** #103.

```rust
pub struct PreApplyInput { pub schema: u32, pub session: String, pub source: ChangeSource, pub paths: Vec<PathChange> }
pub enum ChangeSource { Edit, Undo, Codemod }
pub struct PathChange { pub path: String, pub change: ChangeKind, pub from: Option<String> }  // `from` only for moves
pub enum ChangeKind { Modify, Create, Delete, Move }
```

- Each command runs via the platform shell in its own process group, with the configured timeout; output is captured, trimmed, and passed to the Diagnostics_Mapper from M3.
- Commands with `wait = false` run on a background task; the edit result carries `verification: Pending { id }`, and the outcome is attached as a notice to the session's next tool result and returned by `verify` (VERIFY-11).
- Selection template example: `cargo test {tests}` where `{tests}` expands to affected test names; without a template, the full command runs.
- **Pre-apply checks ([malefica-boundary](../decisions/malefica-boundary.md), PRECHECK-1 to PRECHECK-4):** the Verifier registers the `PreApply` gate. It builds one `PreApplyInput` from the resolved change set, then runs each `[[pre_apply]]` entry in declaration order the same way as a verification command, with the input on standard input. A project without checks pays nothing; the per-change-set cost of starting checks is a target the M1 benchmark gate measures, not a measured figure.
- Pre-apply paths are repository-relative with `/` separators, sorted, and listed once; symbol edits contribute the paths `Resolve` found, undos the paths in their undo point, and codemods (M3) the paths in their preview.
- A pre-apply check's non-zero exit, signal, timeout, spawn failure, or untrusted declaration yields `GateResult::Reject` with error code `pre_apply_check_failed`, the check name, and the trimmed output; from M2, that output passes through tokenization like any model-facing text.
- The JSON Schema for `PreApplyInput` is generated with `schemars` and published under `docs/schemas/pre-apply-v<N>.json` when M1 ships.

## Journal (`hexward-edit`, [undo](../requirements/undo.md))

> **Target design, not built:** #108.

- One directory per undo point under `.hexward/journal/<id>/` with original bytes per path (or an absence marker) and a manifest of resulting hashes, resulting git blob ids (for the logbook and the evidence export), and inverse non-derived records.
- Journal entries are the apply journal entries written from M0 ([undo](../decisions/undo.md)); from M1 they are kept as undo points.
- Undo computes current hashes; any mismatch triggers an approval-style prompt (keep, undo anyway, cancel) on the developer decision channel (UNDO-7, [decision-channel](../decisions/decision-channel.md)); unattended requests cancel.
- Undo itself is applied as a change set through the Pipeline: its conflict check replaces the stale check, then the lease, privacy, rules, pre-apply check, and approval gates run as for any change set, and the apply step produces a new undo point (UNDO-8).

## Hook_Adapter (`hexward-hooks`, [hooks](../requirements/hooks.md))

> **Target design, not built:** #117.

```rust
pub trait HostAdapter { fn id(&self) -> HostId; fn tier(&self) -> SupportTier;
    fn parse(&self, event: &serde_json::Value) -> Result<NativeCall, HookError>;
    fn reply(&self, d: HookDecision) -> serde_json::Value;
    fn install(&self, repo: &Path) -> Result<InstallPlan, HookError>; }
pub enum NativeCall { Read { path: PathBuf }, Edit { path: PathBuf }, Shell { command: String }, Other }
```

- Claude Code is the first full-tier adapter (pre-tool hooks with allow, deny, and ask decisions); its configuration files, `.claude/settings.json` and `.claude/settings.local.json`, are protected paths.
- On a partial-tier host, `install` writes permission configuration that disables the native write tools where the host allows it; on an advisory host, Hexward's tools work but nothing is enforced.
- Each host adapter is a small module with its own tests.
- Hook policy never depends on Hexward sessions; the host's session id from the payload, when present, is recorded with the decision (HOOK-14).
- `install` returns a plan (files and diffs) that `init --host` shows before writing.
- Hook calls carry a short timeout (default 2 seconds) and the configured fallback.
- Writes: any path inside the repository root is in scope (HOOK-2), except opaque files, which are checked only against path rules and protected paths (HOOK-12).
- Fallback without a daemon: the adapter loads configuration files directly (no index needed) and evaluates protected paths and `privacy.local` globs itself (HOOK-4, LOCAL-6, [native-writes](../decisions/native-writes.md)).
- The daemon serves `Hook` requests as soon as configuration is loaded, before the startup scan completes (HOOK-13).
- **Coexistence ([malefica-boundary](../decisions/malefica-boundary.md)):** `install` parses the host's existing configuration, treats every entry Hexward did not write as foreign, keeps foreign entries byte-for-byte, inserts Hexward's entries before them for the same events, and writes the file only after the developer confirms the shown plan. Hexward's entries carry a marker so later installs and `doctor` recognize them. Where a host combines several decisions, deny beats ask and ask beats allow; a host that runs matching hooks concurrently ignores the order, and only that precedence applies. Changing these coexistence rules is a contract change, coordinated with Malefica like the export and pre-apply schemas.
- `doctor` reads each configured host's hook configuration, lists foreign entries per event, and reports whether Hexward's entries come first.

## Approval_Gate (`hexward-approvals`, [approvals](../requirements/approvals.md))

> **Target design, not built:** #112.

- Approval requests have an id, the session, the change set digest, reasons, a rendering (diff, review from M3), and `expires_at` (default 15 minutes after the request, APPROVE-10). The wait before a pending result defaults to 30 seconds so that hosts with 60-second tool timeouts get a result.
- Delivery order: MCP elicitation if the client advertised support; otherwise notify watch subscribers, raise a desktop notification where available, and return `Pending { id }` after the wait.
- Each request has a 6-character confirmation code from a CSPRNG ([decision-channel](../decisions/decision-channel.md)). It is rendered only by developer-facing renderers (elicitation, scry, notification, CLI prompt); the model register, the logbook, the evidence export, and event streams for non-interactive clients carry only the id.
- `hexward approve|deny <id>` (and the undo conflict prompt) open the controlling terminal (`/dev/tty`, `CONIN$` on Windows), refuse to run without one, read the code there, and send it to the daemon, which compares it in constant time. Elicitation and watch view decisions are accepted on their own channel without a code.
- A resubmitted change set with `approval_id` must match the stored digest exactly.

## Tokenizer and Privacy_Guard (`hexward-privacy`, [secret-tokens](../requirements/secret-tokens.md), [local-only](../requirements/local-only.md))

> **Target design, not built:** #125.

- Detectors: a curated pattern set (cloud provider keys, tokens, JWTs, private key blocks, credentialed URLs), and an entropy detector limited to assignment and string-literal contexts, plus the allowlist.
- The vault maps `Hash32(secret) -> token number` and `token -> secret`, per session, in memory only.
- Tokenization runs in the response path after all tools; detokenization runs in the Pipeline's privacy gate and codemod rewrites.
- The ledger hashes original lines (SECRET-7).
- `privacy.local` globs are checked in every serving path and in the hook adapter.
- Tokens are `⟦secret:TAG:N⟧` ([secret-tokens](../decisions/secret-tokens.md)). The vault is keyed by session label and holds a random 2-character base32 `TAG`; it outlives its session for the resume window, then is dropped. Inbound tokens with an unknown `TAG` or `N` reject the change set.
- Literal `⟦secret:` in source is served as `⟦⟦secret:`; inbound `⟦⟦` decodes to `⟦` before tokens are resolved.
- Multi-line detections (for example PEM blocks) are replaced one token per line.

## Logbook (`hexward-logbook`, [logbook](../requirements/logbook.md))

> **Target design, not built:** #133.

- The logbook is its own database, `.hexward/logbook.db`, opened by the Writer_Task alongside `state.db` ([logbook](../decisions/logbook.md)). Appends follow the apply transaction ([undo](../decisions/undo.md)), because SQLite does not commit atomically across two WAL databases.
- After each append, the head `(seq, hash)` is written atomically to `<state dir>/hexward/heads/<repo-hash>`; `hexward logbook anchor` prints it.
- `verify` also accepts `--head <seq>:<hash>`; a chain shorter than, or disagreeing with, any head is reported as tampered.
- Change set entries store keyed hashes plus the git blob id of each path before and after; the evidence export carries the blob ids (LOG-8, EVIDENCE-3).
- Entries are rows in `logbook` with `prev_hash` and `hash = BLAKE3(prev_hash || canonical_json(entry))`.
- `verify` streams entries in order and recomputes hashes.

## Evidence_Exporter (`hexward-logbook`, [evidence-export](../requirements/evidence-export.md))

> **Target design, not built:** #136.

```rust
pub struct EvidenceRecord { pub schema: u32, pub seq: u64, pub chain_hash: Hash32, pub at: i64,
                            pub session: String, pub kind: EvidenceKind, pub details: serde_json::Value }
pub enum EvidenceKind { ChangeSet, Undo, RuleResult, Approval, Verification, HookDecision }
```

- The exporter is a projection of the logbook: it reads entries in sequence order through the Read_Pool, keeps the exported kinds, and maps each to an `EvidenceRecord`. Nothing is stored twice.
- `--follow` subscribes to the event bus for new logbook appends after the backlog is written.
- The JSON Schema for `EvidenceRecord` is generated with `schemars` and published under `docs/schemas/evidence-v<N>.json` when M2 ships.

## Insight (`hexward-insight`, [codemods](../requirements/codemods.md) to [context](../requirements/context.md))

> **Target design, not built:** #142.

- **Codemod_Engine:** `ast-grep-core` pattern and rewrite over full-tier files; a preview is stored in the session under a preview id as a list of `(path, matched ServedLines, replacement)`; apply takes the preview id and converts each match into `LineEdit::Replace` with the served anchors, widening each replacement to whole lines.
- **Impact_Analyzer:** changed symbols come from the change set's index delta; callers via `Ref_Graph`; public API changes by comparing signatures of exported symbols before and after; tests are symbols in test paths or with test attributes that reach changed symbols, plus naming-convention matches and optional `lcov` coverage imported with `hexward coverage import`.
- **Reviewer:** assembles facts from the index delta, journal, rules results, and verifier results; renderers produce JSON, approval card text, and Markdown.
- **Diagnostics_Mapper:** parser per format; each diagnostic maps to `(file, line, col)`, the enclosing symbol, and served lines around it.
- **Context_Builder:** candidate items scored by reference distance, resolution weight, and recency from history; greedy selection by score within the budget estimated with `tiktoken-rs` `cl100k_base`.

## Lease_Manager (`hexward-leases`, [leases](../requirements/leases.md))

> **Target design, not built:** #155.

- Leases are `(session, item, mode, expires_at)` where an item is a file or symbol key; conflicts are a file lease against any lease in that file, or two leases on the same symbol.
- Activity on an item extends the holder's expiry.

## Watch (`hexward-tui`, [watch](../requirements/watch.md))

> **Target design, not built:** #158.

- `ratatui` over `crossterm`, one event channel fed by input, a render tick, and the daemon subscription; display state is a pure fold of events.
- Plain mode prints one line per event using the Message_Catalogue.

## Stats (`hexward-stats`, [stats](../requirements/stats.md))

> **Target design, not built:** #167.

- Stats and recaps are queries over the logbook.
- A reading's tarot card is a pure function of the session's recap facts, evaluated against the ordered card table in the experience guide; the last row always matches (STATS-6).

## Pack_Manager (`hexward-rules`, [packs](../requirements/packs.md))

> **Target design, not built:** #164.

- Built-in packs are TOML files compiled into the binary; installed packs live in `<config dir>/hexward/packs/<name>/<version>/`.
