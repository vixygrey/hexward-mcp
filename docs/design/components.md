---
status: partly-built
decisions: [gate-pipeline, identity, line-anchors, malefica-boundary, project-trust, symbol-references, undo]
areas: [anchors, change-sets, configuration, daemon, freshness, gate-pipeline, grep, hooks, indexing, library, map-and-outline, mcp-server, onboarding, packaging, packs, references, store, structural-index, symbol-edits, symbol-grounding, verification, voice]
---

# Daemon, index, and editing components

<!-- markdownlint-disable MD013 -->

## Components and Interfaces

Rust code is a sketch, not final signatures.
Each section names the requirements it implements.

### IPC protocol (`hexward-protocol`, [daemon](../requirements/daemon.md), [mcp-server](../requirements/mcp-server.md), [library](../requirements/library.md))

> **Target design, not built:** #36.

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

- Frames are length-prefixed JSON over a Unix domain socket (named pipe on Windows), with the socket in the platform runtime or cache directory, named by a hash of the canonical repository path, mode `0600`, and every connection's peer user checked against the daemon's own before any bytes are read (DAEMON-12, DAEMON-13).
- `Hello` negotiates the protocol version and opens a session.
- Model-facing payloads have a text rendering (compact, anchored lines) and a JSON rendering; the MCP_Adapter chooses per client capability.

### Daemon and sessions (`hexward-daemon`, [daemon](../requirements/daemon.md))

> **Target design, not built:** #37.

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

### Store (`hexward-store`, [store](../requirements/store.md))

- One writer thread owns the only read-write `rusqlite::Connection` and drains a bounded `tokio::sync::mpsc` queue in FIFO order; each request is one `IMMEDIATE` transaction, and batch requests (a change set apply, an indexing unit, a migration) run as one transaction.
- `Store::write(f)` commits when `f` returns `Ok` and rolls back when it returns `Err` or panics; a panic is caught, reported as `StoreError::WritePanicked`, and the writer keeps running. Callers use their own error type through `From<StoreError>`.
- The Read_Pool holds a fixed number of read-only connections (default 4) behind a semaphore; `Store::read(f)` runs on a blocking thread, and a connection returns to the pool even if `f` panics.
- Connection settings: WAL journal mode (verified after setting), `synchronous = FULL` so commits are durable before they return ([undo](../decisions/undo.md)), `foreign_keys = ON`, and a busy timeout (default 5 seconds).
- The API is async only, and every SQLite call runs on the writer thread or a blocking thread, never on the async runtime (STORE-4).
- `rusqlite` uses its bundled SQLite, so the binary has no runtime SQLite dependency (PKG-2).
- Migrations are numbered SQL files (`crates/hexward-store/migrations/NNNN_name.sql`) embedded in the binary; `SCHEMA_VERSION` is the last one's number.
- The schema version is the `schema_meta` row with `key = 'version'`; a store without `schema_meta` is at version 0. Migration 0001 creates `schema_meta`, and each task that introduces tables adds the next migration.
- `Store::open` reads the version through the Read_Pool. A version newer than `SCHEMA_VERSION` is refused with `StoreError::SchemaTooNew` and nothing changes. Otherwise each pending migration runs through the Writer_Task in its own transaction, which re-checks the version, runs the SQL, and records the new version; a failure rolls that transaction back, so the store stays at the last version that applied (STORE-5 to STORE-7).

### Indexer and tiers (`hexward-index`, [indexing](../requirements/indexing.md), [structural-index](../requirements/structural-index.md))

> **Target design, not built:** #41.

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

### Index_Validator (`hexward-index`, [freshness](../requirements/freshness.md))

> **Target design, not built:** #47.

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

### Outliner, Grounding_Service, Ref_Graph (`hexward-index`, [map-and-outline](../requirements/map-and-outline.md) to [references](../requirements/references.md))

> **Target design, not built:** #51.

- `outline(file)` returns `ServedLine { line, hash, text }` for every line outside callable bodies and `Placeholder { reference, lines }` for each callable body, plus `file_token` (MAP-2); replacing placeholders with bodies reconstructs the file (MAP-2's property test `outlines_reconstruct_the_file`).
- References ([symbol-references](../decisions/symbol-references.md)) are rendered from `SymbolKey` plus the file path by a per-language scope mapping kept beside each grammar's queries. `SymbolRef::parse` accepts full and short forms; resolution of a short form succeeds only on a unique match (GROUND-5).
- `find_symbol(name)`: exact, case-insensitive, then Damerau–Levenshtein ranking over the `symbols_name` index; a miss returns `NotInIndex { suggestions, grep_hint }`.
- `refs(symbol, dir, depth)`: recursive CTE over `refs` bounded by depth and `limit`; returns edges with resolution.

### Grep_Engine (`hexward-search`, [grep](../requirements/grep.md))

> **Target design, not built:** #55.

- `grep-searcher` and `grep-regex` over the `ignore` walker, filtered to full and content tiers, minus local-only paths from M2.
- Each match is a `ServedLine` with the file token; counts beyond the limit are reported.

### Ledger and anchors (`hexward-edit`, [anchors](../requirements/anchors.md))

> **Target design, not built:** #50.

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
- Every served hash is `blake3::keyed_hash(repo_key, bytes)` (ANCHOR-8, [line-anchors](../decisions/line-anchors.md)). `repo_key` is 32 random bytes created on first start at `<state dir>/hexward/keys/<repo-hash>` with mode `0600`; the daemon loads it once and never serves it. Internal change detection may use plain hashes that never leave the daemon.
- Relocation groups target lines into contiguous runs and searches offsets in `-window..=window`; a run relocates only when exactly one offset matches every line (ANCHOR-9).
- `LineMap` is built from `similar` diff operations: unchanged runs shift, deleted and replaced lines drop, inserted lines are recorded from the edit result.

### Edit_Engine and Pipeline (`hexward-edit`, [change-sets](../requirements/change-sets.md), [symbol-edits](../requirements/symbol-edits.md), [gate-pipeline](../requirements/gate-pipeline.md))

> **Target design, not built:** #66.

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

The Pipeline is a fixed list of gates around one apply step ([gate-pipeline](../decisions/gate-pipeline.md)):

1. `Resolve`: anchors and symbol keys to concrete lines; file tokens for deletes.
2. `Stale`: re-hash targets on disk; relocate within the window or fail.
3. `Lease` (M4).
4. `Privacy` (M2): reject unknown tokens, detokenize known ones, reject edits to local-only files.
5. `Rules` (M1): compute proposed contents in memory and evaluate rules.
6. `PreApply` (M1): run declared pre-apply checks with the resolved paths ([malefica-boundary](../decisions/malefica-boundary.md); see the Verifier).
7. `Approval` (M1).
8. **Apply** ([undo](../decisions/undo.md)): write the apply journal entry (`.hexward/journal/<id>/`, originals plus intended hashes, state `applying`) and `fsync` it; write each file to a temp file in the same directory and `fsync` it; rename into place; then in one Writer_Task transaction update files, symbols, refs, ledgers (remap), and mark the entry `committed`; then append logbook entries (M2). On a rename failure, restore renamed files from originals and abort the transaction. On daemon start, entries still `applying` are rolled back path by path (PIPE-8), and committed entries with missing logbook entries are completed.
9. `Verify` (M1), after apply.
10. `Annotate` (M3): impact and review.

Hexward writes nothing to the working tree in gates 1 to 7.
A pre-apply check is a trusted project command running with the developer's privileges, so Hexward cannot stop it from writing; it receives paths but no content ([malefica-boundary](../decisions/malefica-boundary.md)).

### Config_Loader (`hexward-config`, [configuration](../requirements/configuration.md))

> **Target design, not built:** #85.

```rust
pub struct Resolved { values: BTreeMap<KeyPath, (toml::Value, Source)> }
pub enum Source { Default, User(PathBuf), Project(PathBuf), Pack { name: String, version: String }, Local(PathBuf), Env(String) }
```

- Parse and validate every file against its `schemars` schema before merging; any failure returns `ConfigError { file, key, reason }` and nothing is applied.
- Packs merge between defaults-plus-user and project config ([packs](../requirements/packs.md)).
- A file watcher reloads configuration; an invalid reload keeps the previous configuration and emits a message.
- Schema fields carry a `safety` marker. When merging, a value from the project or a pack layer that is looser than the defaults-plus-user value for a safety key is dropped and recorded as `Ignored { key, layer, reason: Loosening }`, which `config explain` and `doctor` show (CONFIG-6, [project-trust](../decisions/project-trust.md)). Each safety key defines its order (for example `deny` > `ask` > `allow`).
- A reload that changes a safety key, when no approved change set caused it, emits a `SafetyKeyChanged` event and, from M2, a logbook entry (CONFIG-7).
- Trust: `hexward trust` stores `BLAKE3(canonical declared commands)` per repository in `<state dir>/hexward/trust.toml`; the Verifier compares it before running any project or pack command (VERIFY-9).

### Onboarding, Doctor, Status (`hexward-cli`, [onboarding](../requirements/onboarding.md))

> **Target design, not built:** #88.

- `init` (alias `cast`): detect hosts on `PATH` and in known config locations; create `.hexward/`; append `.hexward/` to `.gitignore` if missing; write `hexward.toml` from a template with only detected languages, a verification command guessed from the project's manifest (shown commented if uncertain), and one example rule; start the daemon and index with progress; print the sight card.
- `doctor` (alias `commune`): an ordered list of checks, each returning `Ok`, `Warn { cause, fix }`, or `Fail { cause, fix, safe_to_apply }`.
- `status` (alias `sight`): one `Admin::Status` request rendered as a card.

### Message_Catalogue and rendering (`hexward-voice`, [voice](../requirements/voice.md))

> **Target design, not built:** #86.

```rust
pub struct Message { pub code: MessageCode, pub facts: Facts, pub severity: Severity, pub class: MessageClass }
pub enum MessageClass { Informing, Acting }
pub trait Render { fn render(&self, m: &Message, voice: Voice, caps: TermCaps) -> String; }
pub enum Voice { Familiar, Ritual, Plain, Quiet }
```

- Messages are defined in a catalogue file (TOML) compiled into the binary: per code, the fact fields and a template per voice. A build-time check ensures each voice template references every fact field, except that a `quiet` template may be marked suppressed for messages whose severity needs no attention (VOICE-2's property test `voices_carry_the_same_facts`).
- Every message declares its class. Errors, approval and other decision prompts, protected-path notices, and secret-handling notices are `Acting`; everything else is `Informing`. The build-time check rejects any `Acting` template, in any voice, that contains a word from the experience guide's themed vocabulary or a themed command alias, except the `true name` label on an approval's confirmation code (VOICE-11, [identity](../decisions/identity.md)). The vocabulary and the alias list come from one table that the CLI's command definitions also use, so the check and the commands cannot drift apart.
- Errors carry `what`, `why`, and `next`.
- `TermCaps` covers color depth, width, interactivity, `NO_COLOR`, reduced motion, and screen-reader mode.
- The model register is a separate renderer in `hexward-protocol` with no access to voices or themes.
- Glyphs come from one table with ASCII fallbacks ([identity](../decisions/identity.md)); the renderer chooses the fallback when `TermCaps` reports no Unicode or screen-reader mode is on.
- Seasonal touches (VOICE-10) come from a pure function of the local date (full moon by a fixed synodic-month calculation, and Samhain on 31 October), applied by the renderer only for the `familiar` and `ritual` voices with color allowed and screen-reader mode off.

### Library (`hexward`, [library](../requirements/library.md))

> **Target design, not built:** #82.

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
