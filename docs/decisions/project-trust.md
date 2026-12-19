---
status: accepted
date: 2026-12-11
area: safety
scope: repo
---

# Project trust

Hexward runs no command a project or policy pack declares until the developer trusts that exact declaration, and committed configuration can tighten safety settings but never loosen them, over trusting a cloned repository.
Opening a repository never runs its commands unasked.
The cost is one `hexward trust` per clone and per changed command.

## Decision

- Trust records a hash of the declared commands in the user state directory; any change needs trust again.
- An untrusted verification command is skipped with a hint; an untrusted [pre-apply check](malefica-boundary.md) rejects every change set.
- `hexward init` trusts the configuration it writes.
- Safety keys are the hook policy and fallbacks, approval settings, unattended pre-authorizations, and privacy settings.
- Committed configuration and packs may tighten a safety key; project-local and user configuration and environment variables may loosen it. A loosening from a committed layer is ignored, and `config explain` and `doctor` say so.
- Rules only restrict, so they load from any layer.

## Options considered

- **Trust and a safety floor (chosen):** a shared configuration can't run code or lower protections.
- **Trust the repository's configuration:** opening a clone would run its commands.

## Consequences

- Teams re-trust after changing their declared commands.

## History

- 2026-12-11: decided as ADR-0022; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0022-project-trust.md).
- 2026-12-19: moved from ADR-0022 to this topic file (#214).
