<!-- markdownlint-disable MD013 -->

# Design Document

## Overview

This design implements the [requirements](requirements/README.md).
Intent and rationale live in [docs/vision.md](vision.md), [docs/overview.md](overview.md), and the decision records in [docs/decisions/](decisions/), which this document cites as ADR-NNNN.
User-facing behavior follows [docs/experience.md](experience.md).

Hexward is one Rust binary built from a Cargo workspace (Rust 2024 edition; the release it builds with pinned in `rust-toolchain.toml`, and the oldest supported release in `Cargo.toml`'s `rust-version`), on the Tokio runtime.
A per-repository daemon owns all state; every interface (MCP, hooks, CLI, watch, library client) is a thin client over local IPC.
Property tests use `proptest`; benchmarks use `criterion`.

### Key decisions

1. Library and MCP server, not a harness ([library-and-mcp-server](decisions/library-and-mcp-server.md)).
2. `LINE:HASH` anchors with ledger remapping ([line-anchors](decisions/line-anchors.md)).
3. Stable symbol keys, re-index by diff ([symbol-keys](decisions/symbol-keys.md)).
4. One daemon per repository; one writer, pooled readers ([daemon](decisions/daemon.md)).
5. Verify on read, hashing racy files ([freshness](decisions/freshness.md)).
6. One gate pipeline with a single commit point ([gate-pipeline](decisions/gate-pipeline.md)), with a pre-apply check step for declared commands ([malefica-boundary](decisions/malefica-boundary.md)).
7. Enforcement on native tools through host hooks ([native-writes](decisions/native-writes.md)).
8. Reversible per-session secret tokenization ([secret-tokens](decisions/secret-tokens.md)).
9. Journal-based undo; the index is re-derived ([undo](decisions/undo.md)).
10. Tree-sitter first, references labelled by resolution ([tree-sitter-first](decisions/tree-sitter-first.md)).
11. No model calls, no network client ([no-model-calls](decisions/no-model-calls.md)).
12. Hash-chained operational logbook with an evidence export for provenance tools ([logbook](decisions/logbook.md)).
13. A full occult identity for people, a plain register and plain identifiers for models and tools ([identity](decisions/identity.md)), with plain command names first and plain text wherever a person must act ([identity](decisions/identity.md)).
14. TOML-only configuration ([config](decisions/config.md)).
15. Separate jobs from Malefica, meeting only at the evidence export, hook coexistence, and pre-apply checks ([malefica-boundary](decisions/malefica-boundary.md)).
16. Developer decisions on a channel the agent cannot drive ([decision-channel](decisions/decision-channel.md)).
17. Protected paths for Hexward's and the host's configuration ([protected-paths](decisions/protected-paths.md)).
18. Project trust before declared commands run, and a safety floor ([project-trust](decisions/project-trust.md)).
19. Crash recovery from the apply journal ([undo](decisions/undo.md)).
20. Symbols named by served text references ([symbol-references](decisions/symbol-references.md)).
21. The project is named Hexward ([name](decisions/name.md)).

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

- `hexward-edit` defines `Gate` (checks before apply) and `ApplyObserver` (work after the apply transaction commits, such as logbook appends). The Pipeline runs whatever gates and observers it is given, in the fixed order of [gate-pipeline](decisions/gate-pipeline.md).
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

## Components and Interfaces

Rust code is a sketch, not final signatures.
Each section names the requirements it implements.

### IPC protocol (`hexward-protocol`, [daemon](requirements/daemon.md), [mcp-server](requirements/mcp-server.md), [library](requirements/library.md))

```rust
pub const PROTOCOL_VERSION: u32 = 1;

pub enum Request {
    Hello { client: ClientKind, label: Option<String>, protocol: u32 },
    Tool { call: ToolCall },                  // map, outline, read, ..., lease
    Hook { host: HostId, event: serde_json::Value },
    Admin(AdminRequest),                      // sight, doctor, undo, approve, rules check, logbook, ...
    Subscribe { filter: EventFilter },        // watch
}

pub struct Envelope<T> {
    pub status: Status,                       // Ok | Partial | Pending | Error
    pub payload: Option<T>,
    pub notices: Vec<Notice>,                 // e.g. FileChanged { path }, Relocated { from, to }
    pub hint: Option<String>,
    pub error: Option<ToolError>,             // { code, cause, next }
}
```

- Frames are length-prefixed JSON over a Unix domain socket (named pipe on Windows), with the socket in the platform runtime or cache directory, named by a hash of the canonical repository path, mode `0600`, and peer user checked where the platform allows.
- `Hello` negotiates the protocol version and opens a session.
- Model-facing payloads have a text rendering (compact, anchored lines) and a JSON rendering; the MCP_Adapter chooses per client capability.

### Daemon and sessions (`hexward-daemon`, [daemon](requirements/daemon.md))

```rust
pub struct Daemon { store: Store, sessions: SessionManager, bus: EventBus, engine: Engine, cfg: Arc<ConfigWatch> }
pub struct Session { id: SessionId, label: Option<String>, client: ClientKind, ledger: Ledger, ext: SessionExtensions }   // vault (M2) and leases (M4) live in ext
```

- Startup: take `.hexward/daemon.lock` (holder PID and process start time; a dead holder or reused PID is stale), open the store, run migrations, load configuration, bind the endpoint, then run the startup scan (FRESH-1) in the background; hook decisions are answered as soon as configuration is loaded (HOOK-13).
- The root is found per DAEMON-10 before anything else; each linked worktree and submodule gets its own daemon.
- Clients that find no daemon spawn `hexward daemon --repo <root>` detached and retry the connection with backoff.
- `Hello` carries the client's build id and protocol version. On a build mismatch with compatible protocols the client connects and sends `Admin::RestartWhenIdle`, so the daemon re-executes from the newer binary once no session is connected; incompatible protocols fail with both versions (DAEMON-11).
- Session labels come from `hexward mcp --label <name>` or `HEXWARD_SESSION_LABEL`; without one a session gets a random label and cannot resume. A label held by a live session is rejected (DAEMON-9).
- Idle exit after the configured period with no clients: checkpoint WAL, release the lock, emit a "circle closed" message to any log subscriber.
- `Engine` is the shared core used identically by the daemon and the library's embedded mode (LIB-4).

### Store (`hexward-store`, [store](requirements/store.md))

- One writer thread owns the only read-write `rusqlite::Connection` and drains a bounded `tokio::sync::mpsc` queue in FIFO order; each request is one `IMMEDIATE` transaction, and batch requests (a change set apply, an indexing unit, a migration) run as one transaction.
- `Store::write(f)` commits when `f` returns `Ok` and rolls back when it returns `Err` or panics; a panic is caught, reported as `StoreError::WritePanicked`, and the writer keeps running. Callers use their own error type through `From<StoreError>`.
- The Read_Pool holds a fixed number of read-only connections (default 4) behind a semaphore; `Store::read(f)` runs on a blocking thread, and a connection returns to the pool even if `f` panics.
- Connection settings: WAL journal mode (verified after setting), `synchronous = FULL` so commits are durable before they return ([undo](decisions/undo.md)), `foreign_keys = ON`, and a busy timeout (default 5 seconds).
- The API is async only, and every SQLite call runs on the writer thread or a blocking thread, never on the async runtime (STORE-4).
- `rusqlite` uses its bundled SQLite, so the binary has no runtime SQLite dependency (PKG-2).
- Migrations are numbered SQL files (`crates/hexward-store/migrations/NNNN_name.sql`) embedded in the binary; `SCHEMA_VERSION` is the last one's number.
- The schema version is the `schema_meta` row with `key = 'version'`; a store without `schema_meta` is at version 0. Migration 0001 creates `schema_meta`, and each task that introduces tables adds the next migration.
- `Store::open` reads the version through the Read_Pool. A version newer than `SCHEMA_VERSION` is refused with `StoreError::SchemaTooNew` and nothing changes. Otherwise each pending migration runs through the Writer_Task in its own transaction, which re-checks the version, runs the SQL, and records the new version; a failure rolls that transaction back, so the store stays at the last version that applied (STORE-5 to STORE-7).

### Indexer and tiers (`hexward-index`, [indexing](requirements/indexing.md), [structural-index](requirements/structural-index.md))

```rust
pub enum Tier { Full { lang: LangId }, Content, Opaque { reason: OpaqueReason } }
pub struct SymbolKey { file: FileId, kind: SymbolKind, qualified_path: String, ordinal: u16 }

impl Indexer {
    pub fn classify(&self, path: &Path, head: &[u8], size: u64) -> Tier;
    pub async fn index_file(&self, file: FileId) -> Result<IndexDelta, IndexError>;   // diff, one transaction
    pub async fn index_repo(&self, root: &Path, progress: ProgressSink) -> Result<IndexReport, IndexError>;
}
```

- `classify` uses the grammar registry by extension and shebang, NUL-byte and generated-file markers, and the size cap.
- `index_file` parses with tree-sitter, extracts symbols with tree-sitter tags-style queries per language, computes body hashes, matches by `SymbolKey`, detects renames by body hash among unmatched pairs, and submits the delta.
- References: call and identifier-use queries produce `(from_symbol, target_name)`; resolution looks up the name in the same scope chain, then imports, then the repository. One in-scope definition is `exact`, any other matches are `name_match`, none is `unresolved`.
- Exported symbols are marked using per-language visibility rules (for example `pub` in Rust, `export` in TypeScript, capitalized names in Go).

### Index_Validator (`hexward-index`, [freshness](requirements/freshness.md))

```rust
impl IndexValidator {
    pub async fn startup_scan(&self) -> ScanReport;
    pub async fn on_fs_event(&self, ev: notify::Event);
    pub async fn on_git_change(&self, old: ObjectId, new: ObjectId);
    pub async fn verify(&self, files: &[FileId]) -> Result<(), FreshnessError>;   // before every result
}
```

- `verify` stats each file; a size or mtime difference (or any difference for always-hash paths) triggers a hash comparison; a hash difference triggers `index_file` and `Ledger::drop_external(file)`.
- During bulk scans, pending files are in a `PendingSet`; `verify` awaits them up to the configured timeout.
- The Pipeline adds a change set's paths to an `InFlight` set before its first rename and removes them after the apply transaction commits. Events for in-flight paths are queued and re-checked after commit against the committed hashes, so Hexward's own writes never look external (PIPE-9).
- Changes made by the Pipeline update stored size, mtime, and hash in the apply transaction, so they never look external.

### Outliner, Grounding_Service, Ref_Graph (`hexward-index`, [map-and-outline](requirements/map-and-outline.md) to [references](requirements/references.md))

- `outline(file)` returns `ServedLine { line, hash, text }` for every line outside callable bodies and `Placeholder { reference, lines }` for each callable body, plus `file_token` (MAP-2); replacing placeholders with bodies reconstructs the file (Property 14).
- References ([symbol-references](decisions/symbol-references.md)) are rendered from `SymbolKey` plus the file path by a per-language scope mapping kept beside each grammar's queries. `SymbolRef::parse` accepts full and short forms; resolution of a short form succeeds only on a unique match (GROUND-5).
- `find_symbol(name)`: exact, case-insensitive, then Damerau–Levenshtein ranking over the `symbols_name` index; a miss returns `NotInIndex { suggestions, grep_hint }`.
- `refs(symbol, dir, depth)`: recursive CTE over `refs` bounded by depth and `limit`; returns edges with resolution.

### Grep_Engine (`hexward-search`, [grep](requirements/grep.md))

- `grep-searcher` and `grep-regex` over the `ignore` walker, filtered to full and content tiers, minus local-only paths from M2.
- Each match is a `ServedLine` with the file token; counts beyond the limit are reported.

### Ledger and anchors (`hexward-edit`, [anchors](requirements/anchors.md))

```rust
pub struct Anchor { line: u32, prefix: HexPrefix }
pub struct ServedSet { file: FileId, entries: BTreeMap<u32, Hash32>, file_token: Hash32 }

impl Ledger {
    pub fn record(&mut self, file: FileId, lines: &[(u32, Hash32)], file_token: Hash32);
    pub fn resolve(&self, file: FileId, a: Anchor) -> Result<(u32, Hash32), AnchorError>;   // Unserved | PrefixMismatch
    pub fn remap(&mut self, file: FileId, map: &LineMap);      // from the applied diff
    pub fn drop_external(&mut self, file: FileId);
}
```

- Ledgers live in daemon memory per session and are persisted to `served_lines` on session end and checkpoints, so that a session that reconnects with the same label within `sessions.resume_window` (default 1 hour) resumes them; on resume, entries for files whose current file token differs from the persisted one are dropped (ANCHOR-10).
- Display prefix length defaults to 4 hex characters.
- Every served hash is `blake3::keyed_hash(repo_key, bytes)` (ANCHOR-8, [line-anchors](decisions/line-anchors.md)). `repo_key` is 32 random bytes created on first start at `<state dir>/hexward/keys/<repo-hash>` with mode `0600`; the daemon loads it once and never serves it. Internal change detection may use plain hashes that never leave the daemon.
- Relocation groups target lines into contiguous runs and searches offsets in `-window..=window`; a run relocates only when exactly one offset matches every line (ANCHOR-9).
- `LineMap` is built from `similar` diff operations: unchanged runs shift, deleted and replaced lines drop, inserted lines are recorded from the edit result.

### Edit_Engine and Pipeline (`hexward-edit`, [change-sets](requirements/change-sets.md), [symbol-edits](requirements/symbol-edits.md), [gate-pipeline](requirements/gate-pipeline.md))

```rust
pub enum LineEdit { Replace { targets: Vec<Anchor>, content: Vec<String> }, Remove { targets: Vec<Anchor> },
                    Insert { anchor: Anchor, at: Before | After, content: Vec<String> } }
pub enum SymbolEdit { Replace { key: SymbolKey, content: String }, InsertBefore { key: SymbolKey, content: String },
                      InsertAfter { key: SymbolKey, content: String } }
pub enum FileOp { Create { path: PathBuf, content: String }, Delete { path: PathBuf, token: Hash32 },
                  Move { from: PathBuf, to: PathBuf } }
pub struct ChangeSet { pub edits: Vec<(PathBuf, LineEdit)>, pub symbols: Vec<SymbolEdit>, pub files: Vec<FileOp>,
                       pub approval_id: Option<ApprovalId> }

pub trait Gate: Send + Sync { fn name(&self) -> &'static str; async fn check(&self, cx: &mut GateCx) -> GateResult; }
```

The Pipeline is a fixed list of gates around one apply step ([gate-pipeline](decisions/gate-pipeline.md)):

1. `Resolve`: anchors and symbol keys to concrete lines; file tokens for deletes.
2. `Stale`: re-hash targets on disk; relocate within the window or fail.
3. `Lease` (M4).
4. `Privacy` (M2): reject unknown tokens, detokenize known ones, reject edits to local-only files.
5. `Rules` (M1): compute proposed contents in memory and evaluate rules.
6. `PreApply` (M1): run declared pre-apply checks with the resolved paths ([malefica-boundary](decisions/malefica-boundary.md); see the Verifier).
7. `Approval` (M1).
8. **Apply** ([undo](decisions/undo.md)): write the apply journal entry (`.hexward/journal/<id>/`, originals plus intended hashes, state `applying`) and `fsync` it; write each file to a temp file in the same directory and `fsync` it; rename into place; then in one Writer_Task transaction update files, symbols, refs, ledgers (remap), and mark the entry `committed`; then append logbook entries (M2). On a rename failure, restore renamed files from originals and abort the transaction. On daemon start, entries still `applying` are rolled back path by path (PIPE-8), and committed entries with missing logbook entries are completed.
9. `Verify` (M1), after apply.
10. `Annotate` (M3): impact and review.

Hexward writes nothing to the working tree in gates 1 to 7.
A pre-apply check is a trusted project command running with the developer's privileges, so Hexward cannot stop it from writing; it receives paths but no content ([malefica-boundary](decisions/malefica-boundary.md)).

### Config_Loader (`hexward-config`, [configuration](requirements/configuration.md))

```rust
pub struct Resolved { values: BTreeMap<KeyPath, (toml::Value, Source)> }
pub enum Source { Default, User(PathBuf), Project(PathBuf), Pack { name: String, version: String }, Local(PathBuf), Env(String) }
```

- Parse and validate every file against its `schemars` schema before merging; any failure returns `ConfigError { file, key, reason }` and nothing is applied.
- Packs merge between defaults-plus-user and project config ([packs](requirements/packs.md)).
- A file watcher reloads configuration; an invalid reload keeps the previous configuration and emits a message.
- Schema fields carry a `safety` marker. When merging, a value from the project or a pack layer that is looser than the defaults-plus-user value for a safety key is dropped and recorded as `Ignored { key, layer, reason: Loosening }`, which `config explain` and `doctor` show (CONFIG-6, [project-trust](decisions/project-trust.md)). Each safety key defines its order (for example `deny` > `ask` > `allow`).
- A reload that changes a safety key, when no approved change set caused it, emits a `SafetyKeyChanged` event and, from M2, a logbook entry (CONFIG-7).
- Trust: `hexward trust` stores `BLAKE3(canonical declared commands)` per repository in `<state dir>/hexward/trust.toml`; the Verifier compares it before running any project or pack command (VERIFY-9).

### Onboarding, Doctor, Status (`hexward-cli`, [onboarding](requirements/onboarding.md))

- `init` (alias `cast`): detect hosts on `PATH` and in known config locations; create `.hexward/`; append `.hexward/` to `.gitignore` if missing; write `hexward.toml` from a template with only detected languages, a verification command guessed from the project's manifest (shown commented if uncertain), and one example rule; start the daemon and index with progress; print the sight card.
- `doctor` (alias `commune`): an ordered list of checks, each returning `Ok`, `Warn { cause, fix }`, or `Fail { cause, fix, safe_to_apply }`.
- `status` (alias `sight`): one `Admin::Status` request rendered as a card.

### Message_Catalogue and rendering (`hexward-voice`, [voice](requirements/voice.md))

```rust
pub struct Message { pub code: MessageCode, pub facts: Facts, pub severity: Severity, pub class: MessageClass }
pub enum MessageClass { Informing, Acting }
pub trait Render { fn render(&self, m: &Message, voice: Voice, caps: TermCaps) -> String; }
pub enum Voice { Familiar, Ritual, Plain, Quiet }
```

- Messages are defined in a catalogue file (TOML) compiled into the binary: per code, the fact fields and a template per voice. A build-time check ensures each voice template references every fact field, except that a `quiet` template may be marked suppressed for messages whose severity needs no attention (Property 23).
- Every message declares its class. Errors, approval and other decision prompts, protected-path notices, and secret-handling notices are `Acting`; everything else is `Informing`. The build-time check rejects any `Acting` template, in any voice, that contains a word from the experience guide's themed vocabulary or a themed command alias, except the `true name` label on an approval's confirmation code (VOICE-11, [identity](decisions/identity.md)). The vocabulary and the alias list come from one table that the CLI's command definitions also use, so the check and the commands cannot drift apart.
- Errors carry `what`, `why`, and `next`.
- `TermCaps` covers color depth, width, interactivity, `NO_COLOR`, reduced motion, and screen-reader mode.
- The model register is a separate renderer in `hexward-protocol` with no access to voices or themes.
- Glyphs come from one table with ASCII fallbacks ([identity](decisions/identity.md)); the renderer chooses the fallback when `TermCaps` reports no Unicode or screen-reader mode is on.
- Seasonal touches (VOICE-10) come from a pure function of the local date (full moon by a fixed synodic-month calculation, and Samhain on 31 October), applied by the renderer only for the `familiar` and `ritual` voices with color allowed and screen-reader mode off.

### Library (`hexward`, [library](requirements/library.md))

```rust
pub struct Hexward { inner: Mode }          // Client(IpcClient) | Embedded(Engine)
impl Hexward {
    pub async fn connect(repo: &Path) -> Result<Self, Error>;
    pub async fn embedded(repo: &Path) -> Result<Self, Error>;   // takes the daemon lock
    pub async fn outline(&self, path: &Path) -> Result<Outline, Error>;
    pub async fn edit(&self, cs: ChangeSet) -> Result<EditResult, Error>;
    // ... one method per tool
}
```

### Rules_Engine (`hexward-rules`, [rules](requirements/rules.md))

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
- Command patterns tokenize shell commands with a POSIX-style lexer and match program names and arguments; the documentation states this is best-effort ([native-writes](decisions/native-writes.md)).

### Verifier (`hexward-rules`, [verification](requirements/verification.md), IMPACT-4, DIAG-3)

```rust
pub struct PreApplyInput { pub schema: u32, pub session: String, pub source: ChangeSource, pub paths: Vec<PathChange> }
pub enum ChangeSource { Edit, Undo, Codemod }
pub struct PathChange { pub path: String, pub change: ChangeKind, pub from: Option<String> }  // `from` only for moves
pub enum ChangeKind { Modify, Create, Delete, Move }
```

- Each command runs via the platform shell in its own process group, with the configured timeout; output is captured, trimmed, and passed to the Diagnostics_Mapper from M3.
- Commands with `wait = false` run on a background task; the edit result carries `verification: Pending { id }`, and the outcome is attached as a notice to the session's next tool result and returned by `verify` (VERIFY-11).
- Selection template example: `cargo test {tests}` where `{tests}` expands to affected test names; without a template, the full command runs.
- **Pre-apply checks ([malefica-boundary](decisions/malefica-boundary.md), VERIFY-12 to VERIFY-15):** the Verifier registers the `PreApply` gate. It builds one `PreApplyInput` from the resolved change set, then runs each `[[pre_apply]]` entry in declaration order the same way as a verification command, with the input on standard input. A project without checks pays nothing; the per-change-set cost of starting checks is a target the M1 benchmark gate measures, not a measured figure.
- Pre-apply paths are repository-relative with `/` separators, sorted, and listed once; symbol edits contribute the paths `Resolve` found, undos the paths in their undo point, and codemods (M3) the paths in their preview.
- A pre-apply check's non-zero exit, signal, timeout, spawn failure, or untrusted declaration yields `GateResult::Reject` with error code `pre_apply_check_failed`, the check name, and the trimmed output; from M2, that output passes through tokenization like any model-facing text.
- The JSON Schema for `PreApplyInput` is generated with `schemars` and published under `docs/schemas/pre-apply-v<N>.json` when M1 ships.

### Journal (`hexward-edit`, [undo](requirements/undo.md))

- One directory per undo point under `.hexward/journal/<id>/` with original bytes per path (or an absence marker) and a manifest of resulting hashes, resulting git blob ids (for the logbook and the evidence export), and inverse non-derived records.
- Journal entries are the apply journal entries written from M0 ([undo](decisions/undo.md)); from M1 they are kept as undo points.
- Undo computes current hashes; any mismatch triggers an approval-style prompt (keep, undo anyway, cancel) on the developer decision channel (UNDO-7, [decision-channel](decisions/decision-channel.md)); unattended requests cancel.
- Undo itself is applied as a change set through the Pipeline: its conflict check replaces the stale check, then the lease, privacy, rules, pre-apply check, and approval gates run as for any change set, and the apply step produces a new undo point (UNDO-8).

### Hook_Adapter (`hexward-hooks`, [hooks](requirements/hooks.md))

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
- Fallback without a daemon: the adapter loads configuration files directly (no index needed) and evaluates protected paths and `privacy.local` globs itself (HOOK-4, LOCAL-6, [native-writes](decisions/native-writes.md)).
- The daemon serves `Hook` requests as soon as configuration is loaded, before the startup scan completes (HOOK-13).
- **Coexistence ([malefica-boundary](decisions/malefica-boundary.md)):** `install` parses the host's existing configuration, treats every entry Hexward did not write as foreign, keeps foreign entries byte-for-byte, inserts Hexward's entries before them for the same events, and writes the file only after the developer confirms the shown plan. Hexward's entries carry a marker so later installs and `doctor` recognize them. Where a host combines several decisions, deny beats ask and ask beats allow; a host that runs matching hooks concurrently ignores the order, and only that precedence applies. Changing these coexistence rules is a contract change, coordinated with Malefica like the export and pre-apply schemas.
- `doctor` reads each configured host's hook configuration, lists foreign entries per event, and reports whether Hexward's entries come first.

### Approval_Gate (`hexward-approvals`, [approvals](requirements/approvals.md))

- Approval requests have an id, the session, the change set digest, reasons, a rendering (diff, review from M3), and `expires_at` (default 15 minutes after the request, APPROVE-10). The wait before a pending result defaults to 30 seconds so that hosts with 60-second tool timeouts get a result.
- Delivery order: MCP elicitation if the client advertised support; otherwise notify watch subscribers, raise a desktop notification where available, and return `Pending { id }` after the wait.
- Each request has a 6-character confirmation code from a CSPRNG ([decision-channel](decisions/decision-channel.md)). It is rendered only by developer-facing renderers (elicitation, scry, notification, CLI prompt); the model register, the logbook, the evidence export, and event streams for non-interactive clients carry only the id.
- `hexward approve|deny <id>` (and the undo conflict prompt) open the controlling terminal (`/dev/tty`, `CONIN$` on Windows), refuse to run without one, read the code there, and send it to the daemon, which compares it in constant time. Elicitation and watch view decisions are accepted on their own channel without a code.
- A resubmitted change set with `approval_id` must match the stored digest exactly.

### Tokenizer and Privacy_Guard (`hexward-privacy`, [secret-tokens](requirements/secret-tokens.md), [local-only](requirements/local-only.md))

- Detectors: a curated pattern set (cloud provider keys, tokens, JWTs, private key blocks, credentialed URLs), and an entropy detector limited to assignment and string-literal contexts, plus the allowlist.
- The vault maps `Hash32(secret) -> token number` and `token -> secret`, per session, in memory only.
- Tokenization runs in the response path after all tools; detokenization runs in the Pipeline's privacy gate and codemod rewrites.
- The ledger hashes original lines (SECRET-7).
- `privacy.local` globs are checked in every serving path and in the hook adapter.
- Tokens are `⟦secret:TAG:N⟧` ([secret-tokens](decisions/secret-tokens.md)). The vault is keyed by session label and holds a random 2-character base32 `TAG`; it outlives its session for the resume window, then is dropped. Inbound tokens with an unknown `TAG` or `N` reject the change set.
- Literal `⟦secret:` in source is served as `⟦⟦secret:`; inbound `⟦⟦` decodes to `⟦` before tokens are resolved.
- Multi-line detections (for example PEM blocks) are replaced one token per line.

### Logbook (`hexward-logbook`, [logbook](requirements/logbook.md))

- The logbook is its own database, `.hexward/logbook.db`, opened by the Writer_Task alongside `state.db` ([logbook](decisions/logbook.md)). Appends follow the apply transaction ([undo](decisions/undo.md)), because SQLite does not commit atomically across two WAL databases.
- After each append, the head `(seq, hash)` is written atomically to `<state dir>/hexward/heads/<repo-hash>`; `hexward logbook anchor` prints it.
- `verify` also accepts `--head <seq>:<hash>`; a chain shorter than, or disagreeing with, any head is reported as tampered.
- Change set entries store keyed hashes plus the git blob id of each path before and after; the evidence export carries the blob ids (LOG-8, EVIDENCE-3).
- Entries are rows in `logbook` with `prev_hash` and `hash = BLAKE3(prev_hash || canonical_json(entry))`.
- `verify` streams entries in order and recomputes hashes.

### Evidence_Exporter (`hexward-logbook`, [evidence-export](requirements/evidence-export.md))

```rust
pub struct EvidenceRecord { pub schema: u32, pub seq: u64, pub chain_hash: Hash32, pub at: i64,
                            pub session: String, pub kind: EvidenceKind, pub details: serde_json::Value }
pub enum EvidenceKind { ChangeSet, Undo, RuleResult, Approval, Verification, HookDecision }
```

- The exporter is a projection of the logbook: it reads entries in sequence order through the Read_Pool, keeps the exported kinds, and maps each to an `EvidenceRecord`. Nothing is stored twice.
- `--follow` subscribes to the event bus for new logbook appends after the backlog is written.
- The JSON Schema for `EvidenceRecord` is generated with `schemars` and published under `docs/schemas/evidence-v<N>.json` when M2 ships.

### Insight (`hexward-insight`, [codemods](requirements/codemods.md) to [context](requirements/context.md))

- **Codemod_Engine:** `ast-grep-core` pattern and rewrite over full-tier files; a preview is stored in the session under a preview id as a list of `(path, matched ServedLines, replacement)`; apply takes the preview id and converts each match into `LineEdit::Replace` with the served anchors, widening each replacement to whole lines.
- **Impact_Analyzer:** changed symbols come from the change set's index delta; callers via `Ref_Graph`; public API changes by comparing signatures of exported symbols before and after; tests are symbols in test paths or with test attributes that reach changed symbols, plus naming-convention matches and optional `lcov` coverage imported with `hexward coverage import`.
- **Reviewer:** assembles facts from the index delta, journal, rules results, and verifier results; renderers produce JSON, approval card text, and Markdown.
- **Diagnostics_Mapper:** parser per format; each diagnostic maps to `(file, line, col)`, the enclosing symbol, and served lines around it.
- **Context_Builder:** candidate items scored by reference distance, resolution weight, and recency from history; greedy selection by score within the budget estimated with `tiktoken-rs` `cl100k_base`.

### Lease_Manager (`hexward-leases`, [leases](requirements/leases.md))

- Leases are `(session, item, mode, expires_at)` where an item is a file or symbol key; conflicts are a file lease against any lease in that file, or two leases on the same symbol.
- Activity on an item extends the holder's expiry.

### Watch (`hexward-tui`, [watch](requirements/watch.md))

- `ratatui` over `crossterm`, one event channel fed by input, a render tick, and the daemon subscription; display state is a pure fold of events.
- Plain mode prints one line per event using the Message_Catalogue.

### Stats (`hexward-stats`, [stats](requirements/stats.md))

- Stats and recaps are queries over the logbook.
- A reading's tarot card is a pure function of the session's recap facts, evaluated against the ordered card table in the experience guide; the last row always matches (STATS-6).

### Pack_Manager (`hexward-rules`, [packs](requirements/packs.md))

- Built-in packs are TOML files compiled into the binary; installed packs live in `<config dir>/hexward/packs/<name>/<version>/`.

## Data Models

### Repository store schema (core tables)

```sql
CREATE TABLE schema_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);

CREATE TABLE files (
  id INTEGER PRIMARY KEY, path TEXT NOT NULL UNIQUE,
  tier TEXT NOT NULL CHECK (tier IN ('full','content','opaque')),
  lang TEXT, size INTEGER NOT NULL, mtime_ns INTEGER NOT NULL,
  file_hash BLOB, always_hash INTEGER NOT NULL DEFAULT 0, local_only INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE symbols (
  id INTEGER PRIMARY KEY,
  file_id INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE,
  kind TEXT NOT NULL, qualified_path TEXT NOT NULL, ordinal INTEGER NOT NULL DEFAULT 0,
  name TEXT NOT NULL, signature TEXT, exported INTEGER NOT NULL DEFAULT 0, is_test INTEGER NOT NULL DEFAULT 0,
  start_line INTEGER NOT NULL, end_line INTEGER NOT NULL, start_byte INTEGER NOT NULL, end_byte INTEGER NOT NULL,
  body_hash BLOB NOT NULL,
  UNIQUE (file_id, kind, qualified_path, ordinal)
);
CREATE INDEX symbols_name ON symbols(name);

CREATE TABLE refs (
  from_symbol INTEGER NOT NULL REFERENCES symbols(id) ON DELETE CASCADE,
  target_name TEXT NOT NULL,
  to_symbol INTEGER REFERENCES symbols(id) ON DELETE SET NULL,
  resolution TEXT NOT NULL CHECK (resolution IN ('exact','name_match','unresolved')),
  line INTEGER NOT NULL
);
CREATE INDEX refs_to ON refs(to_symbol);
CREATE INDEX refs_from ON refs(from_symbol);

CREATE TABLE imports (file_id INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE, target TEXT NOT NULL, PRIMARY KEY (file_id, target));
CREATE TABLE history (file_id INTEGER NOT NULL, commit_id TEXT NOT NULL, at INTEGER NOT NULL, PRIMARY KEY (file_id, commit_id));   -- M3, last 500 commits (CONTEXT-5)

CREATE TABLE served_lines (session_label TEXT NOT NULL, file_id INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE,
  entries BLOB NOT NULL, file_token BLOB NOT NULL, updated_at INTEGER NOT NULL, PRIMARY KEY (session_label, file_id));

CREATE TABLE undo points (id INTEGER PRIMARY KEY, session TEXT NOT NULL, at INTEGER NOT NULL, kind TEXT NOT NULL,
  manifest TEXT NOT NULL, undone_by INTEGER);

-- logbook.db ([logbook](decisions/logbook.md))
CREATE TABLE logbook (seq INTEGER PRIMARY KEY, at INTEGER NOT NULL, session TEXT, kind TEXT NOT NULL,
  details TEXT NOT NULL, prev_hash BLOB NOT NULL, hash BLOB NOT NULL);

CREATE TABLE approvals (id TEXT PRIMARY KEY, session TEXT NOT NULL, digest BLOB NOT NULL, reasons TEXT NOT NULL,
  state TEXT NOT NULL CHECK (state IN ('pending','approved','denied','expired')), expires_at INTEGER NOT NULL, decided_at INTEGER);

CREATE TABLE leases (session TEXT NOT NULL, item TEXT NOT NULL, mode TEXT NOT NULL, expires_at INTEGER NOT NULL,
  PRIMARY KEY (session, item));                                   -- M4

CREATE TABLE coverage (test_symbol INTEGER, file_id INTEGER, PRIMARY KEY (test_symbol, file_id));   -- M3
```

### Configuration example

```toml
# hexward.toml
extends = ["builtin:secrets-hygiene"]

[index]
exclude = ["vendor/**"]
always_hash = ["mnt/shared/**"]

[privacy]
local = ["secrets/**", "config/production.toml"]
allow_secrets = ["tests/fixtures/fake_keys.txt"]

[hooks]
native_edits = "deny"

[approvals]
unattended = "deny"

[[verify]]
name = "check"
run = "cargo check --message-format=json"
mode = "blocking"
scope = "change"

[[verify]]
name = "tests"
run = "cargo test"
select = "cargo test {tests}"
mode = "blocking"
scope = "change"
on_blocking_failure = "keep"

[[pre_apply]]
name = "edit-check"
run = "scripts/check-edit"  # reads the change set's paths as JSON on standard input

[[rule]]
id = "no-unsafe-in-network"
kind = "pattern"
lang = "rust"
pattern = "unsafe { $$$ }"
paths = ["src/network/**"]
message = "No unsafe code in the network module."
severity = "block"

[[rule]]
id = "deletes-need-approval"
kind = "path"
glob = "**"
action = "delete"
severity = "approve"
```

User config (`<config dir>/hexward/config.toml`) holds `voice` (`familiar`, `ritual`, `plain`, or `quiet`), `theme`, `color`, and personal defaults.

### Envelope examples

Text rendering (model register):

```text
status: error
error: stale  src/billing/invoice.rs 31:5f90 changed on disk
next: read(path: "src/billing/invoice.rs", lines: "25-40"), then retry the edit
```

JSON rendering:

```json
{ "status": "ok",
  "payload": { "applied": true, "undo_point": 42, "anchors": { "src/billing/invoice.rs": ["31:77c2", "32:1a0e"] } },
  "notices": [ { "kind": "relocated", "path": "src/billing/invoice.rs", "from": 30, "to": 31 } ],
  "hint": null }
```

## Error Handling

Principles:

- **Typed errors everywhere,** with a code, cause, and next action.
- **Fail closed on safety, open on convenience.** Gates that protect files, secrets, or rules deny when they cannot decide; read conveniences degrade with a notice.
- **Nothing partial.** A change set either applies completely or not at all.
- **Announce degraded modes once per session** through the Message_Catalogue.

| Condition | Behavior | Requirements |
| :--- | :--- | :--- |
| Daemon lock held by a live process | Exit, name holder | DAEMON-3 |
| Newer store schema | Refuse to start, report versions | STORE-7 |
| Migration fails | Roll back that migration; stay at the previous version | STORE-6 |
| Pending file wait timeout | Typed error | FRESH-5 |
| Unknown path or symbol | Typed error with closest matches | READ-4, GROUND-2 |
| Bad regex | Typed error with pattern | GREP-4 |
| Unserved anchor or prefix mismatch | Reject | ANCHOR-3 |
| Stale line, no unique relocation | Reject as stale | ANCHOR-5 |
| Create on existing path | Reject | CHANGE-3 |
| Delete with wrong or missing file token | Reject | CHANGE-4 |
| Invalid configuration | Report file, key, reason; apply nothing | CONFIG-4 |
| Blocking rule violation | Reject before apply | RULES-5 |
| File write failure during apply | Restore files, roll back | PIPE-5 |
| Verification timeout | Kill process group, report | VERIFY-6 |
| Undo conflict with later edits | Ask; cancel when unattended | UNDO-3, UNDO-4 |
| Daemon unreachable from hook | Configured fallback | HOOK-4 |
| Unattended approval | Deny unless pre-authorized | APPROVE-5, APPROVE-6 |
| Unknown secret token inbound | Reject | SECRET-5 |
| Local-only file requested | Withheld notice | LOCAL-1 |
| Logbook chain broken | Report first broken entry | LOG-4 |
| Codemod preview stale | Reject | CODEMOD-4 |
| Enforced lease conflict | Reject, name holder | LEASE-3 |
| Range has no unique relocation offset | Reject as stale | ANCHOR-9 |
| Loosening safety value in a committed layer | Ignore it; report in `config explain` and `doctor` | CONFIG-6 |
| Change set touches a protected path | Require approval, or reject for `.hexward/` and `.git/` | RULES-8, RULES-9 |
| Apply journal entry left `applying` at start | Roll back; report paths changed since | PIPE-8 |
| Untrusted declared command | Skip it; report with a `hexward trust` hint | VERIFY-9, VERIFY-10 |
| Pre-apply check fails, times out, cannot start, or is untrusted | Reject before approval and apply; name the check and return its trimmed output | VERIFY-14 |
| Decision without a developer channel or code | Reject and log | APPROVE-8, APPROVE-9 |
| Token with unknown tag or number | Reject | SECRET-10 |
| Logbook shorter than a recorded head | Report tampering | LOG-4 |

## Testing Strategy

- **Property tests:** every property below is mandatory, implemented once with `proptest` (at least 256 cases, shrinking on), and tagged with its number. Generators live in `hexward-bench` test-support: source trees in several languages with many duplicate lines, ignore rules, edit sequences with injected external changes and failure points, configuration layers, rule sets, secret-bearing text, event streams, and multi-session schedules.
- **Example and edge tests** cover command wiring, message rendering snapshots in every voice, and single fault conditions.
- **Integration tests** run real daemons against real git repositories, real `hexward mcp` sessions driven by a scripted MCP client, real hook payloads recorded from supported hosts, and verification commands with timeouts.
- **Smoke tests** check that the binary has no network client or model code, that grammars are statically linked, and that it runs in a clean container.
- **Task suite** runs per milestone gate on a reference machine.
- **CI matrix:** Linux from M0, Windows from M5.
- **Spec checks:** CI runs `cargo xtask check` (requirement-to-task, property-to-task, and capability-to-requirement coverage, reference validity, task group and crate milestone order, internal links, and the Markdown lint, which runs rumdl) on every change.

## Correctness Properties

_A property is a statement that must hold for every valid execution, linking requirements to machine-checked guarantees._

### Property 1: Anchors address duplicate lines exactly

_For any_ file in which many lines are identical and any served subset, every served line resolves from its anchor to exactly its own position, and an anchor whose prefix does not match the served hash at its line is rejected.

**Validates:** ANCHOR-1, ANCHOR-2, ANCHOR-3, ANCHOR-7

### Property 2: Served positions stay true after edits

_For any_ sequence of applied change sets on a file, every served entry `(line, hash)` in every session satisfies `hash == keyed_hash(line content on disk)`, and no applied change set produces a file-changed notice.

**Validates:** ANCHOR-6, CHANGE-6, PIPE-9

### Property 3: Stale edits are rejected or uniquely relocated

_For any_ edit and any external change after serving, the edit is applied only if every contiguous run of target lines still has its served hashes at its position or at exactly one shared offset within the window; otherwise it is rejected and the file equals the externally changed content.

**Validates:** ANCHOR-4, ANCHOR-5, ANCHOR-9

### Property 4: Edits match the line model

_For any_ file and valid change set, the resulting files equal applying the same operations to their lists of lines, and every returned anchor resolves in a follow-up edit.

**Validates:** CHANGE-1, CHANGE-6, SYMEDIT-3

### Property 5: Change sets are all or nothing

_For any_ change set and any injected failure point, including a process crash followed by a restart, either every file, index row, ledger, journal entry, and logbook entry reflects the whole set, or every one equals its prior state, except that a path changed after the crash is left as it is and reported.

**Validates:** CHANGE-2, PIPE-3, PIPE-4, PIPE-5, PIPE-7, PIPE-8

### Property 6: File operations keep the index one to one

_For any_ create on an existing path the change set is rejected; for any delete without the current file token it is rejected; after any applied delete the file's rows are gone; after any move the file keeps its identity, served lines, and symbol rows.

**Validates:** CHANGE-3, CHANGE-4, CHANGE-5

### Property 7: Symbol edits require a current body

_For any_ symbol edit, it applies only if the symbol's body hash equals the hash last served to the session.

**Validates:** SYMEDIT-1, SYMEDIT-2

### Property 8: The pipeline never touches files before apply

_For any_ change set rejected at any gate before apply, the working tree, index, and ledgers are unchanged.

**Validates:** PIPE-1, PIPE-2, PIPE-3, PIPE-6

### Property 9: The index equals a fresh index

_For any_ starting tree, sequence of change sets, and external modifications, after validation the index equals a fresh indexing of the current tree, up to row ids.

**Validates:** INDEX-3, SYMBOL-1, FRESH-1, FRESH-2

### Property 10: Stable keys survive re-indexing

_For any_ file re-indexed after edits that leave some bodies unchanged, those symbols keep their row ids; for any rename recognized by body hash, the row id is kept.

**Validates:** SYMBOL-4, SYMBOL-5

### Property 11: Queries reflect disk

_For any_ external change made before a query, including same-size changes within one timestamp tick, the query's result for that file reflects the current content, and the affected sessions receive a file-changed notice.

**Validates:** FRESH-4, FRESH-7, FRESH-8

### Property 12: Tier classification is total and exclusive

_For any_ generated tree with ignore rules, every non-ignored file is in exactly one tier, opaque files have no hash, and no ignored file is recorded.

**Validates:** INDEX-1, INDEX-2, INDEX-3

### Property 13: Interrupted indexing converges

_For any_ interruption point, the partial index contains only complete per-file units, and resuming yields the same index as an uninterrupted run.

**Validates:** INDEX-4, INDEX-5

### Property 14: Outlines reconstruct the file

_For any_ full-tier file, the outline contains every line outside callable bodies and no line inside them, and replacing each placeholder with its symbol's body reconstructs the original file.

**Validates:** MAP-2, MAP-4

### Property 15: Grounding never invents names

_For any_ index and query, an indexed name returns its locations, and a missing name returns not-in-index with every suggestion drawn from existing symbols.

**Validates:** GROUND-1, GROUND-2, GROUND-4

### Property 16: Reference traversal equals breadth-first search

_For any_ generated reference graph, direction, and depth, `refs` returns the same set as breadth-first search to that depth, every edge carries a resolution, and truncation is reported.

**Validates:** REFS-1, REFS-2, REFS-4

### Property 17: Grep equals a reference scan

_For any_ tree and pattern, `grep` returns exactly the matching lines of non-ignored, non-opaque, non-local-only files, each with a valid anchor.

**Validates:** GREP-1, GREP-2, GREP-3, LOCAL-2

### Property 18: Writer order and migration atomicity

_For any_ interleaving of submitters, writes apply in queue order preserving each submitter's order; _for any_ migration failure point, the store stays at its prior version with unchanged data.

**Validates:** STORE-2, STORE-5, STORE-6

### Property 19: One daemon per repository

_For any_ schedule of concurrent client starts on one repository, exactly one daemon holds the lock, all clients connect to it, and a stale lock is reclaimed.

**Validates:** DAEMON-1, DAEMON-2, DAEMON-3, DAEMON-4

### Property 20: Configuration precedence per key

_For any_ set of layers and packs, each resolved key equals the value from the highest layer that sets it, `explain` names that layer, and an invalid file applies nothing.

**Validates:** CONFIG-1, CONFIG-2, CONFIG-3, CONFIG-4, PACK-1, PACK-5

### Property 21: Envelopes are always well formed

_For any_ tool call, including failing ones, the result validates against the envelope schema, and every error has a code, a cause, and a next action.

**Validates:** MCP-4, MCP-5

### Property 22: Model-facing text has no decoration

_For any_ tool result, description, or hook message, the text contains no emoji, no word from the themed vocabulary in docs/experience.md, no status glyph or mark, and no color codes.

**Validates:** MCP-7

### Property 23: Voices carry the same facts

_For any_ message and fact values, every rendering a voice shows contains every fact of the message, `quiet` shows every message that needs attention, every error rendering contains what, why, and next, and every rendering of an `Acting` message contains no themed word or themed command alias beyond the `true name` label.

**Validates:** VOICE-1, VOICE-2, VOICE-3, VOICE-11

### Property 24: Terminal capabilities are respected

_For any_ combination of `NO_COLOR`, interactivity, reduced motion, and screen-reader mode, the rendered output contains no color codes, animation frames, or glyphs where forbidden.

**Validates:** VOICE-4, VOICE-5, VOICE-6

### Property 25: Library modes agree

_For any_ sequence of operations, client mode and embedded mode return equal results.

**Validates:** LIB-1, LIB-4

### Property 26: Rules equal a reference matcher and block before apply

_For any_ proposed change and rule set, reported violations equal a reference matcher's, a `block` violation leaves files unchanged, and a `warn` violation applies with the warning reported.

**Validates:** RULES-2, RULES-3, RULES-5, RULES-6

### Property 27: Verification outcomes follow mode and scope

_For any_ command results, a blocking failure is reported and keeps or undoes the change according to configuration, an advisory failure is reported only, full-scope commands never run per change, background results reach the session exactly once, and timeouts are reported.

**Validates:** VERIFY-2, VERIFY-3, VERIFY-4, VERIFY-6, VERIFY-11

### Property 28: Undo is exact and never clobbers

_For any_ change set, undo restores prior file contents and the index; if a file changed afterwards, no file is overwritten without a decision, and unattended undo cancels; an undo is rejected wherever an equivalent change set would be; an undo can itself be undone.

**Validates:** UNDO-1, UNDO-2, UNDO-3, UNDO-4, UNDO-6, UNDO-8

### Property 29: Hook decisions equal policy

_For any_ native call and configuration, the hook's decision equals the policy's decision for that call, and an unreachable daemon yields the decision computed from configuration alone.

**Validates:** HOOK-1, HOOK-2, HOOK-3, HOOK-4, HOOK-12, LOCAL-4, LOCAL-6

### Property 30: Approval-required changes never apply unapproved

_For any_ change set requiring approval, nothing is applied without a recorded, unexpired approval whose digest matches, unattended runs deny unless the class is pre-authorized, and every request and decision is logged.

**Validates:** APPROVE-3, APPROVE-4, APPROVE-5, APPROVE-6, APPROVE-7, APPROVE-10

### Property 31: Tokenization round trips

_For any_ text containing secrets and literal token-shaped text, no served output contains a detected secret, served line numbers equal disk line numbers, the same secret maps to the same token within a vault, and an edit made through tokens writes the original bytes.

**Validates:** SECRET-1, SECRET-2, SECRET-4, SECRET-7, SECRET-8, SECRET-9

### Property 32: Unknown tokens are rejected

_For any_ inbound content containing a token-shaped string absent from the session vault, or with an unknown tag or number, the change set is rejected and nothing is written; a token never resolves to a different secret.

**Validates:** SECRET-5, SECRET-10

### Property 33: Local-only files are never served

_For any_ tool call and `privacy.local` configuration, no result contains content, symbols, or signatures from a local-only file, and no change set touching a local-only path applies.

**Validates:** LOCAL-1, LOCAL-3, LOCAL-5

### Property 34: The logbook is complete and tamper-evident

_For any_ run, every required event has exactly one entry, no entry contains source text, a secret, or a plain content hash other than a git blob id, the chain verifies, and any modified or deleted entry at or before the most recent recorded head is detected.

**Validates:** LOG-1, LOG-2, LOG-3, LOG-4, LOG-7, LOG-8

### Property 35: Codemod preview equals apply

_For any_ pattern and rewrite, the applied change set contains exactly the previewed replacements, and any change to a matched file after preview rejects the apply.

**Validates:** CODEMOD-1, CODEMOD-2, CODEMOD-3, CODEMOD-4

### Property 36: Impact equals reference reachability

_For any_ reference graph and change, reported callers equal reachability to the configured depth, public API changes equal a reference signature diff of exported symbols, and affected tests include every test that reaches a changed symbol.

**Validates:** IMPACT-1, IMPACT-3

### Property 37: Reviews are deterministic

_For any_ change set, two reviews produce identical facts, and the facts equal those derived independently from the index delta, journal, and logbook.

**Validates:** REVIEW-1, REVIEW-2

### Property 38: Diagnostics map to real anchors

_For any_ recognized diagnostic output, every mapped diagnostic names an existing file and line, its enclosing symbol, and anchors that resolve for the session.

**Validates:** DIAG-1, DIAG-2

### Property 39: Context fits its budget

_For any_ candidates, scores, and budget, the returned items are the highest-ranked prefix that fits the budget, and the omitted list names every other candidate.

**Validates:** CONTEXT-2, CONTEXT-3, CONTEXT-4

### Property 40: Leases never conflict in enforced mode

_For any_ multi-session schedule in enforced mode, no two sessions hold conflicting leases, no change set touches another session's leased item, expired leases are released, and a session's leases end with it.

**Validates:** LEASE-1, LEASE-2, LEASE-3, LEASE-6

### Property 41: Watch state is a pure fold

_For any_ event sequence and any split of it into render ticks, the display state depends only on the events, equals the state after replaying them into a freshly started view (so scry can reconnect), and shows every pending approval until it is decided or expires.

**Validates:** WATCH-1

### Property 42: Retired

Retired with commit provenance (formerly requirement 37) by [logbook](decisions/logbook.md). This number is not reused.

### Property 45: Host installs preserve other tools' hooks

_For any_ host configuration containing foreign hook entries, installing Hexward leaves every foreign entry byte-for-byte unchanged, places Hexward's entries ahead of them for each shared event, and reinstalling produces the same file.

**Validates:** HOOK-8

### Property 43: Stats agree with the logbook

_For any_ logbook, recap and stats figures equal the corresponding aggregations of logbook entries, and token savings are labelled estimates.

**Validates:** STATS-1, STATS-2, STATS-5

### Property 44: The evidence export is a faithful projection

_For any_ logbook and starting point, the export equals the logbook entries of the exported kinds after that point, in sequence order, each carrying the entry's sequence number and chain hash, with no source text or secret value in any record.

**Validates:** EVIDENCE-1, EVIDENCE-2, EVIDENCE-4, EVIDENCE-5

### Property 46: Developer decisions need a developer channel

_For any_ approval or undo conflict, no decision is accepted from a non-interactive client or without the matching confirmation code, and the code never appears in a model-facing result, the logbook, the evidence export, or a non-interactive event stream.

**Validates:** UNDO-7, APPROVE-8, APPROVE-9

### Property 47: Protected paths change only with approval

_For any_ change set or native call, a change to `hexward.toml`, a pack file, or a host configuration file applies only with a recorded approval, a change to `.hexward/` or `.git/` never applies, and no configuration lowers either.

**Validates:** RULES-8, RULES-9, HOOK-11

### Property 48: Untrusted configuration neither runs commands nor loosens safety

_For any_ layers and trust records, a declared command runs only when its exact declaration is trusted, and every resolved safety key is at least as strict as the value from defaults and user configuration unless a developer-written layer loosens it.

**Validates:** CONFIG-6, VERIFY-9, VERIFY-10

### Property 49: Served hashes are keyed

_For any_ file and served view, every anchor prefix and file token equals the keyed hash under the repository key, no served value equals the plain hash, and changing the key changes every served hash.

**Validates:** ANCHOR-8

### Property 50: Symbol references round-trip

_For any_ index, every served symbol reference resolves to exactly its symbol, and a short form resolves only when exactly one symbol matches, otherwise listing every candidate.

**Validates:** SYMBOL-8, GROUND-5

### Property 51: Resumed ledgers match disk

_For any_ session label, schedule of disconnects, and external changes within the resume window, a resumed ledger contains only entries whose hashes match disk, and a label held by a live session is never reused.

**Validates:** DAEMON-9, ANCHOR-10

### Property 52: Every reading draws exactly one card

_For any_ session facts, the card table yields exactly one card, the same facts always yield the same card, and the card agrees with the first matching row of the experience guide's table.

**Validates:** STATS-6

### Property 53: Pre-apply checks see every path and refuse before apply

_For any_ change set of line edits, symbol edits, file operations, or an undo, and any outcome of each declared pre-apply check, every check that runs receives exactly the paths the apply step would touch, each with its kind of change, and a check that does not pass leaves files, index, ledgers, and pending approvals unchanged and stops the remaining checks.

**Validates:** PIPE-3, VERIFY-13, VERIFY-14

## Requirement Coverage

Criteria not covered by a property are covered by example, edge, integration, or smoke tests listed per task in [tasks.md](tasks.md).

| Requirement | Component | Milestone |
| :--- | :--- | :--- |
| 1 | Daemon and sessions | M0 |
| 2 | IPC protocol, MCP_Adapter | M0 |
| 3 | Store | M0 |
| 4, 5 | Indexer | M0 |
| 6 | Index_Validator | M0 |
| 7–10 | Outliner, Grounding_Service, Ref_Graph | M0 |
| 11 | Grep_Engine | M0 |
| 12 | Ledger | M0 |
| 13, 14, 22 | Edit_Engine and Pipeline | M0, M1 |
| 15 | Config_Loader | M0 |
| 16 | Onboarding, Doctor, Status | M0 |
| 17 | Message_Catalogue | M0 |
| 18 | Library | M0 |
| 19 | Benchmark_Harness | all |
| 20 | Packaging and smoke tests | all |
| 21 | Rules_Engine | M1 |
| 23 | Verifier | M1 |
| 24 | Journal | M1 |
| 25 | Hook_Adapter | M1 |
| 26 | Approval_Gate | M1 |
| 27, 28 | Tokenizer, Privacy_Guard | M2 |
| 29 | Logbook | M2 |
| 41 | Evidence_Exporter | M2 |
| 30–34 | Insight | M3 |
| 35 | Lease_Manager | M4 |
| 36 | Watch | M4 |
| 37 | Retired | n/a |
| 39 | Stats | M5 |
| 38 | Pack_Manager | M5 |
| 40 | Themes, completions, Windows | M5 |
