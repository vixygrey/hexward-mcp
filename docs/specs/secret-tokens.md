---
spec: secret-tokens
paths: [crates/hexward-privacy/src/tokenizer.rs, crates/hexward-privacy/src/tokenizer/**]
anchored: true
---

# Secret tokenization

## Purpose

As a Developer, I want secrets kept out of my agent's view without breaking its edits.

**Capabilities:** F23

**Milestone:** M2

## Requirements

- **SECRET-1:** When any tool result is about to leave the Daemon, the Tokenizer MUST replace each detected secret with a token of the form `⟦secret:TAG:N⟧`, where `TAG` identifies the session's vault ([secret-tokens](../decisions/secret-tokens.md)).
  Check: inspection, until the property test `tokenization_round_trips` in #127 passes.
- **SECRET-2:** The Tokenizer MUST map the same secret to the same token within a session.
  Check: inspection, until the property test `tokenization_round_trips` in #127 passes.
- **SECRET-3:** The Tokenizer MUST keep the token vault only in Daemon memory and MUST NOT write it to disk, the logbook, or the event stream.
  Check: inspection, in the review of #125.
- **SECRET-4:** When a change set or codemod contains tokens from the session's vault, the Pipeline MUST replace them with the original values before the rules step.
  Check: inspection, until the property test `tokenization_round_trips` in #127 passes.
- **SECRET-5:** If inbound content contains a token-shaped string not in the session's vault, the Pipeline MUST reject the change set.
  Check: inspection, until the property test `unknown_tokens_are_rejected` in #128 passes.
- **SECRET-6:** The Tokenizer MUST detect cloud provider keys, API tokens, JWTs, private key blocks, connection strings and URLs with credentials, and values of at least 20 characters whose Shannon entropy over their characters is at least 4.0 bits per character in assignment or string-literal context, and MUST skip values matching the project allowlist.
  Check: inspection, in the review of #125.
- **SECRET-7:** When a served line contains a token, the Ledger MUST record the hash of the original line, not the tokenized line.
  Check: inspection, until the property test `tokenization_round_trips` in #127 passes.
- **SECRET-8:** The Tokenizer MUST escape literal token-shaped text in served content by doubling its opening bracket.
  Check: inspection, until the property test `tokenization_round_trips` in #127 passes.
- **SECRET-9:** The Tokenizer MUST tokenize a secret that spans several lines line by line, so that served line numbers equal disk line numbers.
  Check: inspection, until the property test `tokenization_round_trips` in #127 passes.
- **SECRET-10:** When a session ends, the Tokenizer MUST keep its vault in Daemon memory only for the ledger resume window, give a session resumed by the same label that vault, and otherwise reject tokens whose tag or number is unknown.
  Check: inspection, until the property test `unknown_tokens_are_rejected` in #128 passes.
- **SECRET-11:** The Pipeline MUST unescape escaped token-shaped text in inbound content before checking tokens under SECRET-5, so that literal token-shaped text round-trips byte-exactly (SECRET-8).
  Check: inspection, until the property test `tokenization_round_trips` in #127 passes.

## Non-goals

- Detecting every secret; detection is best-effort, and only local-only files are guaranteed never to be served.
- Controlling what the host sends its model.

## Related decisions

- [secret-tokens](../decisions/secret-tokens.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/secret-tokens.md).
- 2026-12-22: the property Checks name their planned property tests instead of design property numbers, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/secret-tokens.md).
- 2026-12-23: SECRET-11 split out of SECRET-8; and SECRET-6 gives each bound a value or a link, because each requirement should hold one testable behaviour (#227); [the old text](https://github.com/vixygrey/hexward-mcp/blob/03901baf40b7f299c5e03a2c154c1f8a2f1322b8/docs/requirements/secret-tokens.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/secret-tokens.md).
