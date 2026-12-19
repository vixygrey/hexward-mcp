---
status: accepted
date: 2026-12-10
area: privacy
scope: repo
---

# Secret tokens

Secrets in served text become session-tagged tokens, `⟦secret:TAG:N⟧`, kept in a memory-only vault and restored on the way in, over one-way redaction.
Edits round-trip byte-exactly, and a token never resolves to a different secret.
The cost is that detection is best-effort; only local-only files are guaranteed never to be served.

## Decision

- Detectors for key and token formats, private keys, connection strings, and high-entropy assignments run on all text before it leaves the daemon.
- A vault belongs to a session label and stays in daemon memory for the resume window. It is never written to disk, the logbook, or the event stream.
- The same secret gets the same token within a vault, and inbound tokens are restored before the rules step.
- An inbound token with an unknown tag or number is rejected.
- Literal token text in a file is escaped by doubling its opening bracket, and a multi-line secret gets one token per line.
- Files matching `privacy.local` are never served, only a notice with path and size. A project allowlist suppresses false positives.

## Options considered

- **Tagged, reversible tokens (chosen):** reconnects can make old tokens unusable, never wrong.
- **Tokens numbered per session:** after a resume, a token could name a different secret.
- **One-way redaction:** the model would write placeholders back into files.

## Consequences

- Files that mention the token syntax can be read and edited.

## History

- 2026-12-10: decided as ADR-0008, superseded by ADR-0024; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0008-reversible-secret-tokenization.md).
- 2026-12-11: decided as ADR-0024; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0024-session-tagged-secret-tokens.md).
- 2026-12-19: moved from ADR-0008 and ADR-0024 to this topic file (#214).
