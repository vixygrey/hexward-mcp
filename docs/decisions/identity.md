---
status: accepted
date: 2026-12-10
area: identity
scope: repo
---

# Identity

Hexward commits to an occult identity wherever a person is informed, and stays plain wherever a model reads, a program calls, or a person must act, over a lightly themed voice.
Malefica follows the same rules and links here, so knowing one tells you how the other behaves.
The cost is that some people will pass on the theme.

## Decision

- Plain always: model-facing text, including tool names, descriptions, results, hook messages, and secret tokens; identifiers, such as configuration keys, file names, JSON fields, error codes, crates, and spec ids; and the protocol commands `mcp`, `hook`, `daemon`, and `evidence export`.
- Plain command names are primary in help, completions, and documents; themed names are aliases, and install instructions use only plain names.
- Errors, approval prompts, and safety notices have no themed word in any voice. Labels are plain.
- The theme belongs where a person is informed: status, the feed, resolved catches, recaps, idle messages, and seasonal touches. Every themed word has a plain alias.
- The `plain` and `quiet` voices and screen-reader mode carry no theme.
- The lexicon, voices, glyphs, themes, and recaps are in [The Book of Shadows](../experience.md). A change to these rules is made here and in Malefica together.

## Options considered

- **Full identity, plain where it matters (chosen):** distinct, and clear where it counts.
- **Themed primary commands and themed errors:** slower to act on, and different from Malefica.
- **A lightly themed voice:** not the project the maintainer wants.

## Consequences

- Nothing a model, script, or link depends on is themed.

## History

- 2026-12-10: decided as ADR-0013, superseded by ADR-0019; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0013-voice-and-personality.md).
- 2026-12-11: decided as ADR-0019, superseded by ADR-0030; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0019-witchy-voice.md).
- 2026-12-11: decided as ADR-0030, amended by ADR-0031; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0030-full-occult-identity.md).
- 2026-12-11: decided as ADR-0031, amended by ADR-0032 and ADR-0034; [its last text](https://github.com/vixygrey/hexward-mcp/blob/cdb5ac99c1679fce4f161aa5e3397aee3c42ac4c/docs/decisions/0031-plain-where-it-matters.md).
- 2026-12-19: moved from ADR-0013, ADR-0019, ADR-0030 and ADR-0031 to this topic file (#214).
