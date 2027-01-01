<!-- markdownlint-disable MD013 -->

# Glossary

Each entry gives the term, its name in the specs where different, and its plain meaning.
Themed words follow the vocabulary rules in [The Book of Shadows](experience.md).

## Structure

- **Daemon** (`Daemon`): the per-repository background process that owns all of Hexward's state ([daemon](decisions/daemon.md)).
- **Session** (`Session`): one connected client, usually one agent's MCP connection. Each session has its own ledger and token vault.
- **Client**: anything that talks to the daemon: `hexward mcp`, `hexward hook`, the CLI, `hexward watch`, or the library in client mode.
- **Embedded mode**: the library running the daemon's engine in-process, for Rust programs.
- **Host**: the agent application Hexward plugs into, such as Claude Code.
- **Host support tier**: full (hooks that can deny or ask), partial (permission configuration only, which can turn off native write tools where the host allows), or advisory (neither: Hexward's tools work, but nothing is enforced).
- **Hook coexistence**: the rules for sharing a host's hook configuration with other tools: Hexward keeps their entries, places its own first, and returns only its own decision ([malefica-boundary](decisions/malefica-boundary.md)).
- **Malefica**: a separate verification and provenance layer by the same author, and the successor to TrueNorth MCP. It proves what happened; Hexward helps it happen correctly.
- **Store** (`Store`): the SQLite database `.hexward/state.db`, with one writer task and a pool of readers.
- **Writer task** (`Writer_Task`): the single task that applies every write, in order.
  Not: writer thread.

## Index

- **Indexing** (*weaving*; the index is *the tapestry*): building or refreshing the index of the repository.
- **Tier** (`Tier`): how a file is indexed. *Full*: a grammar exists, so symbols and references are extracted. *Content*: text without a grammar, served and editable but without symbols. *Opaque*: binary, generated, or oversized, tracked by path only.
- **Symbol key** (`Symbol_Key`): the stable identity of a symbol: file, kind, qualified path, and ordinal ([symbol-keys](decisions/symbol-keys.md)).
- **Body hash**: the BLAKE3 hash of a symbol's source span.
- **Symbol reference**: the text form of a symbol that tools serve and accept, such as `src/billing/invoice.rs#Invoice.apply_discount` ([symbol-references](decisions/symbol-references.md)).
- **Racy file**: a file modified so recently that its timestamp cannot prove it unchanged, so it is hashed on every check ([freshness](decisions/freshness.md)).
- **Reference tokenizer**: `cl100k_base`, used to estimate token counts; host models tokenize differently, so every count is an estimate.
- **Reference resolution**: `exact`, `name_match`, or `unresolved`, stating how precisely a reference was matched to a definition.
- **Freshness** (`Index_Validator`): keeping the index equal to the files on disk ([freshness](decisions/freshness.md)).
- **Verify on read**: checking each file in a result against disk before returning it.
- **Outline**: a folded view of a file: signatures, types, and imports, with bodies collapsed.

## Editing

- **Anchor** (`Anchor`): a `LINE:PREFIX` tag on a served line, for example `142:a3f9` ([line-anchors](decisions/line-anchors.md)).
- **Served line**: a line some tool returned to a session. Only served lines can be edited.
- **Resume window**: how long a disconnected session's served lines and vault are kept for a session that reconnects with the same label (default 1 hour).
- **Ledger** (`Ledger`): the per-session record of served lines (line number and full hash), remapped after every applied edit.
- **File token**: the file-level hash served with any file view; required to delete a file.
- **Relocation**: accepting an anchor whose line moved, when exactly one line within the window has the served hash.
- **Change set** (`Change_Set`): a group of edits and file operations applied all-or-nothing.
- **Gate pipeline** (`Pipeline`): the fixed sequence of checks every change set passes before and after the apply step ([gate-pipeline](decisions/gate-pipeline.md)).
- **Apply step**: the single step at which files change on disk.
  Not: commit point.
- **Undo point** (*seal* in the `familiar` voice): the state before one applied change set, which `undo` restores; one per change set ([undo](decisions/undo.md)).
- **Journal**: the stored original contents that make undo possible.
- **Apply journal entry**: the record written before files change, with each path's original content and intended hash, used to finish or roll back a change set after a crash ([undo](decisions/undo.md)).
- **Keyed hash**: a BLAKE3 hash computed with a per-repository secret key; every hash Hexward serves is keyed ([line-anchors](decisions/line-anchors.md)).

## Rules and safety

- **Rule** (`Rule`): a deterministic check in `hexward.toml` or a policy pack. Kinds: path, pattern, dependency, rewrite limit, command.
- **Pattern rule**: a rule written as a structural code pattern, matched with tree-sitter.
- **Verification command** (`Verification_Command`): a project command (build, lint, test) run after a change, blocking or advisory.
- **Pre-apply check**: a project command declared under `[[pre_apply]]`, run with the paths a change set touches before approval and apply; if it does not pass, the change set is rejected ([malefica-boundary](decisions/malefica-boundary.md)).
- **Approval** (`Approval`): a developer decision required before a change set is applied.
- **Confirmation code** (*true name*): a short random code shown only to the developer with each approval or undo decision, required by `hexward approve`, `hexward deny`, and `hexward undo` ([decision-channel](decisions/decision-channel.md)).
- **Protected path**: `hexward.toml`, pack files, host hook configuration, `.hexward/`, and `.git/`; changes need approval or are rejected ([protected-paths](decisions/protected-paths.md)).
- **Trust**: the developer's recorded agreement to run the commands a project declares, given with `hexward trust` ([project-trust](decisions/project-trust.md)).
- **Safety key**: a configuration key that committed project configuration and packs can tighten but never loosen.
- **Unattended policy**: what happens to approvals when no developer can answer (deny by default).
- **Hook decision**: `allow`, `deny`, or `ask`, returned to the host for a native tool call.
- **Token** (secret token): a placeholder such as `⟦secret:k3:7⟧` that stands for a detected secret; `k3` is the vault tag ([secret-tokens](decisions/secret-tokens.md)).
- **Vault**: the in-memory map from tokens to original values for one session label, identified by the tag inside each token.
- **Local-only file**: a file matched by `privacy.local`, never served by Hexward.
- **Feedback** (verification): fast results that help the agent fix its own change, which is what Hexward's verification provides. Feedback commands are declared in `hexward.toml`.
- **Evidence** (verification): results a provenance tool observed and bound to a commit, which is Malefica's job, not Hexward's. Evidence commands are declared in Malefica's configuration, and may be the same commands as the feedback ones.
- **Chain head**: the sequence number and hash of the latest logbook entry, recorded outside the repository to detect truncation.
- **Logbook** (`Logbook`): the hash-chained operational record of what happened ([logbook](decisions/logbook.md)).
- **Evidence export** (`Evidence_Exporter`): selected logbook entries written as versioned JSON Lines for provenance tools to consume.

## Insight and leases (MLP)

- **Codemod**: a structural search-and-replace applied as one change set.
- **Impact**: the symbols, callers, public API, and tests a change touches.
- **Affected tests**: the subset of tests that impact analysis says can observe a change.
- **Review**: a deterministic summary of a change set.
- **Diagnostic** (`Diagnostic`): a parsed compiler, linter, or test message mapped to a symbol and anchors.
- **Context bundle**: the ranked, budgeted set of outlines and lines returned by `context`.
- **Coven**: several sessions working in one repository (plain: multiple agents); also the project's contributors.
- **Lease** (`Lease`): a session's claim on files or symbols, advisory or enforced, with an expiry.
- **Policy pack**: a reusable, versioned set of rules that a project can extend.

## Experience

- **Voice**: `familiar`, `ritual`, `plain`, or `quiet`; changes wording, never facts ([identity](decisions/identity.md)).
- **Model register**: the terse, structured style used for everything a model reads.
- **Envelope**: the common shape of every tool result: status, payload, notices, hint.
- **Sight**: Hexward's status in this repository (`hexward status`, alias `sight`).
- **Scry**: the live activity view (`hexward watch`, alias `scry`).
- **Grimoire**: the logbook as the developer sees it (`hexward logbook`, aliases `grimoire` and `audit`).
- **Ward**: a rule, or any protection that refuses an unsafe change; "ward held" means one blocked a change.
- **Seal**: an undo point, in the `familiar` voice.
- **Moment**: a highlighted event in scry, such as a caught stale edit or a ward that held.
- **Recap** (a *reading*): the short summary written when a session ends, drawn as a tarot card chosen from the session's facts (`hexward recap`, alias `reading`).
- **Ritual**: the most theatrical of the four voices.
- **Themed alias**: a themed command name, such as `cast` for `init`, that works exactly like the plain name it stands for; plain names are primary ([identity](decisions/identity.md)).
- **Themed lexicon**: every themed word (ward, tome, pact, oath, true name, veil, forbidden file, seal, unbinding, transmutation, divination, tapestry, familiar, waking, and more) with its plain meaning and its command is listed in [The Book of Shadows](experience.md#4-vocabulary).
- **Task suite**: the benchmark that runs agents on representative tasks with and without Hexward.

## Components

The component names used in the requirements, each with what it does and the crate that holds it ([docs/design/](design/README.md)).

- **`Daemon`**: the per-repository process that owns all state (`hexward-daemon`).
- **`Session_Manager`**: opens, labels, resumes, and closes sessions (`hexward-daemon`).
- **`MCP_Adapter`**: `hexward mcp`, the stdio MCP server that forwards tool calls to the daemon (`hexward-mcp`).
- **The store, its writer, and its read pool** (`Store`, `Writer_Task`, `Read_Pool`): the SQLite store, its single writer, and its read-only connections (`hexward-store`).
- **`Indexer`**: walks the repository, classifies tiers, and extracts symbols, references, and imports (`hexward-index`).
- **`Index_Validator`**: keeps the index equal to the files on disk (`hexward-index`).
- **`Outliner`**: produces folded outlines (`hexward-index`).
- **`Grounding_Service`**: answers `map`, `read`, and `find_symbol`, and resolves symbol references (`hexward-index`).
- **`Ref_Graph`**: answers `refs` by traversing references (`hexward-index`).
- **`Grep_Engine`**: live pattern search (`hexward-search`).
- **`Ledger`**: the per-session record of served lines (`hexward-edit`).
- **`Edit_Engine`**: turns edits and file operations into a change set (`hexward-edit`).
- **`Pipeline`**: the gate pipeline every change set passes (`hexward-edit`).
- **`Journal`**: apply journal entries and undo points (`hexward-edit`).
- **`Config_Loader`**: reads, validates, and merges configuration layers (`hexward-config`).
- **`Onboarding`**: `hexward init` and host setup (`hexward-cli`).
- **`Doctor`**: `hexward doctor` (`hexward-cli`).
- **`Message_Catalogue`**: every developer-facing message in every voice (`hexward-voice`).
- **`Library`**: the Rust API in client and embedded modes (`hexward`).
- **`Benchmark_Harness`**: property tests, fixtures, and the task suite (`hexward-bench`).
- **`Rules_Engine`**: evaluates rules (`hexward-rules`).
- **`Verifier`**: runs verification commands (`hexward-rules`).
- **`Pack_Manager`**: loads and installs policy packs (`hexward-rules`).
- **`Hook_Adapter`**: `hexward hook` and one adapter per host (`hexward-hooks`).
- **`Approval_Gate`**: approval requests and developer decisions (`hexward-approvals`).
- **`Tokenizer`**: replaces secrets with tokens and back (`hexward-privacy`).
- **`Privacy_Guard`**: withholds local-only files (`hexward-privacy`).
- **`Logbook`**: the hash-chained operational record (`hexward-logbook`).
- **`Evidence_Exporter`**: `hexward evidence export`, a projection of the logbook for provenance tools (`hexward-logbook`).
- **The insight tools** (`Codemod_Engine`, `Impact_Analyzer`, `Reviewer`, `Diagnostics_Mapper`, `Context_Builder`): the codemod engine, impact analyzer, reviewer, diagnostics mapper, and context builder (`hexward-insight`).
- **`Lease_Manager`**: leases across sessions (`hexward-leases`).
- **`Watch`**: the live view behind `hexward watch` (`hexward-tui`).
- **`Stats`**: recaps and stats (`hexward-stats`).
- **`CLI`**: the `hexward` command and its subcommands (`hexward-cli`).
