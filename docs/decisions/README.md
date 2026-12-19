<!-- markdownlint-disable MD013 -->

# Pacts

*The decision records.*

Each file records Hexward's current decision on one topic, in the format Muniment's [decision-records](https://github.com/vixygrey/muniment/blob/main/docs/decisions/decision-records.md) sets out.
The rules every repository on the estate follows are estate-wide and live in [Muniment's decision records](https://github.com/vixygrey/muniment/tree/main/docs/decisions); Hexward keeps no copy.
Write a record only for a decision above the threshold that record sets: copy [_template.md](_template.md) to `<topic>.md`, then run `hedgewitch tend --index` to write its row in the table below, which Hedgewitch generates.

<!-- tend:topics -->

| Topic | Area | Scope | Status |
| :--- | :--- | :--- | :--- |
| [Configuration](config.md) | config | repo | Accepted |
| [Daemon](daemon.md) | runtime | repo | Accepted |
| [Decision channel](decision-channel.md) | safety | repo | Accepted |
| [Freshness](freshness.md) | index | repo | Accepted |
| [Gate pipeline](gate-pipeline.md) | editing | repo | Accepted |
| [Identity](identity.md) | identity | repo | Accepted |
| [Library and MCP server](library-and-mcp-server.md) | scope | repo | Accepted |
| [Line anchors](line-anchors.md) | editing | repo | Accepted |
| [Logbook](logbook.md) | logbook | repo | Accepted |
| [Malefica boundary](malefica-boundary.md) | integration | repo | Accepted |
| [Name](name.md) | identity | repo | Accepted |
| [Native writes](native-writes.md) | enforcement | repo | Accepted |
| [No model calls](no-model-calls.md) | scope | repo | Accepted |
| [Project trust](project-trust.md) | safety | repo | Accepted |
| [Protected paths](protected-paths.md) | safety | repo | Accepted |
| [Secret tokens](secret-tokens.md) | privacy | repo | Accepted |
| [Symbol keys](symbol-keys.md) | index | repo | Accepted |
| [Symbol references](symbol-references.md) | index | repo | Accepted |
| [Tree-sitter first](tree-sitter-first.md) | index | repo | Accepted |
| [Undo and recovery](undo.md) | editing | repo | Accepted |

<!-- /tend:topics -->

## Former numbers

Hexward's numbered records, and the topic each now lives in.
Each link in the first column is the record's last text.

| Former record | Now |
| :--- | :--- |
| [ADR-0001](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0001-library-and-mcp-server.md) | [Library and MCP server](library-and-mcp-server.md) |
| [ADR-0002](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0002-line-hash-anchors.md) | [Line anchors](line-anchors.md) |
| [ADR-0003](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0003-stable-symbol-keys.md) | [Symbol keys](symbol-keys.md) |
| [ADR-0004](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0004-per-repo-daemon.md) | [Daemon](daemon.md) |
| [ADR-0005](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0005-verify-on-read.md) | [Freshness](freshness.md) |
| [ADR-0006](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0006-gate-pipeline.md) | [Gate pipeline](gate-pipeline.md) |
| [ADR-0007](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0007-enforcement-through-host-hooks.md) | [Native writes](native-writes.md) |
| [ADR-0008](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0008-reversible-secret-tokenization.md) | [Secret tokens](secret-tokens.md) |
| [ADR-0009](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0009-undo-journal.md) | [Undo and recovery](undo.md) |
| [ADR-0010](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0010-tree-sitter-first.md) | [Tree-sitter first](tree-sitter-first.md) |
| [ADR-0011](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0011-no-model-calls.md) | [No model calls](no-model-calls.md) |
| [ADR-0012](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0012-hash-chained-logbook.md) | [Logbook](logbook.md) |
| [ADR-0013](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0013-voice-and-personality.md) | [Identity](identity.md) |
| [ADR-0014](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0014-toml-only-config.md) | [Configuration](config.md) |
| [ADR-0015](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0015-truenorth-separation.md) | [Malefica boundary](malefica-boundary.md) |
| [ADR-0016](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0016-operational-logbook-and-evidence-export.md) | [Logbook](logbook.md) |
| [ADR-0017](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0017-compass-and-truenorth-boundary.md) | [Malefica boundary](malefica-boundary.md) |
| [ADR-0018](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0018-hexward-name.md) | [Name](name.md) |
| [ADR-0019](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0019-witchy-voice.md) | [Identity](identity.md) |
| [ADR-0020](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0020-developer-decision-channel.md) | [Decision channel](decision-channel.md) |
| [ADR-0021](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0021-protected-paths.md) | [Protected paths](protected-paths.md) |
| [ADR-0022](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0022-project-trust.md) | [Project trust](project-trust.md) |
| [ADR-0023](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0023-keyed-line-anchors.md) | [Line anchors](line-anchors.md) |
| [ADR-0024](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0024-session-tagged-secret-tokens.md) | [Secret tokens](secret-tokens.md) |
| [ADR-0025](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0025-native-write-policy.md) | [Native writes](native-writes.md) |
| [ADR-0026](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0026-apply-journal-recovery.md) | [Undo and recovery](undo.md) |
| [ADR-0027](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0027-logbook-store-and-anchors.md) | [Logbook](logbook.md) |
| [ADR-0028](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0028-racy-freshness.md) | [Freshness](freshness.md) |
| [ADR-0029](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0029-symbol-references.md) | [Symbol references](symbol-references.md) |
| [ADR-0030](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0030-full-occult-identity.md) | [Identity](identity.md) |
| [ADR-0031](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0031-plain-where-it-matters.md) | [Identity](identity.md) |
| [ADR-0032](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0032-shared-issue-forms.md) | Muniment's [issue-forms](https://github.com/vixygrey/muniment/blob/main/docs/decisions/issue-forms.md) |
| [ADR-0033](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0033-record-decisions.md) | Muniment's [decision-records](https://github.com/vixygrey/muniment/blob/main/docs/decisions/decision-records.md) |
| [ADR-0034](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0034-malefica-boundary-and-pre-apply-checks.md) | [Malefica boundary](malefica-boundary.md) |
