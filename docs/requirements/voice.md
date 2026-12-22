---
area: voice
paths: [crates/hexward-voice/**]
anchored: false
---

# Voice and output

## Purpose

As a Developer, I want Hexward to be pleasant to read and easy to script, so that it's both enjoyable and practical.

**Capabilities:** F16

**Milestone:** M0

## Requirements

- **VOICE-1:** THE Message_Catalogue MUST hold every developer-facing message, each with a code, its facts, and renderings for the `familiar`, `ritual`, `plain`, and `quiet` voices ([identity](../decisions/identity.md)).
  Check: the test for Property 23.
- **VOICE-2:** THE Message_Catalogue MUST render every fact of a message in each voice that shows it; the `quiet` voice MUST show only messages that need attention (errors, safety catches, and pending decisions), and MUST show those with all their facts.
  Check: the test for Property 23.
- **VOICE-3:** EVERY error message MUST state what happened, why, and what to do next.
  Check: the test for Property 23.
- **VOICE-4:** WHERE `NO_COLOR` is set or output is not a terminal, THE CLI MUST emit no color, animation, or box drawing.
  Check: the test for Property 24.
- **VOICE-5:** WHERE `HEXWARD_REDUCED_MOTION` is set, THE CLI MUST show no animation.
  Check: the test for Property 24.
- **VOICE-6:** WHERE screen-reader mode is set, THE CLI MUST use the `plain` voice, words instead of glyphs, and no animation.
  Check: the test for Property 24.
- **VOICE-7:** THE CLI MUST accept `--json` on every command that reports a result, and emit output matching a published schema; the protocol commands `mcp`, `hook`, and `daemon` and interactive `watch` are exempt, and `watch --plain` serves scripts instead.
  Check: review of task 8.3.
- **VOICE-8:** THE CLI MUST show a progress animation only after 300ms of waiting.
  Check: review of task 8.3.
- **VOICE-9:** THE CLI MUST name each command by the plain name in the experience guide's command table and accept its themed alias as the same command, and help and completions MUST show the plain name first, followed by the alias ([identity](../decisions/identity.md)).
  Check: review of task 8.3.
- **VOICE-10:** WHERE the date is a full moon (computed locally) or Samhain, THE CLI MUST show the experience guide's seasonal spinner color and reading lines only in the `familiar` and `ritual` voices, with color allowed and screen-reader mode off, and MUST change no fact and no model-facing text.
  Check: review of task 8.3.
- **VOICE-11:** THE Message_Catalogue MUST render errors, approval and other decision prompts, protected-path notices, and secret-handling notices with no word from the experience guide's themed vocabulary and no themed command alias, in every voice, except the `true name` label on an approval's confirmation code ([identity](../decisions/identity.md)).
  Check: the test for Property 23.

## Non-goals

- Themed text where a model reads, a program parses, or a person must act.

## Related decisions

- [identity](../decisions/identity.md)

## History

- 2026-12-19: first recorded (#214).
