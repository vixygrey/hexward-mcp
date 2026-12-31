---
status: partly-built
decisions: [logbook]
specs: [anchors, approvals, change-sets, codemods, configuration, context, daemon, freshness, gate-pipeline, grep, hooks, leases, local-only, logbook, pre-apply-checks, read, rules, secret-tokens, store, symbol-grounding, undo, verification]
---

# Data models and error handling

<!-- markdownlint-disable MD013 -->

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

-- logbook.db ([logbook](../decisions/logbook.md))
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
| Change set replaces or removes a line twice | Reject with `overlapping`, naming each line's file and number and the edits that target it | CHANGE-10 |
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
| Pre-apply check fails, times out, cannot start, or is untrusted | Reject before approval and apply; name the check and return its trimmed output | PRECHECK-3 |
| Decision without a developer channel or code | Reject and log | APPROVE-8, APPROVE-9 |
| Token with unknown tag or number | Reject | SECRET-10 |
| Logbook shorter than a recorded head | Report tampering | LOG-4 |
