---
spec: voice
paths: [crates/hexward-voice/**]
anchored: false
---

# Voice and output

## Purpose

As a Developer, I want Hexward to be pleasant to read and easy to script, so that it's both enjoyable and practical.

**Capabilities:** F16

**Milestone:** M0

## Requirements

- **VOICE-1:** The Message_Catalogue MUST hold every developer-facing message, each with a code, its facts, and renderings for the `familiar`, `ritual`, `plain`, and `quiet` voices ([identity](../decisions/identity.md)).
  Test: `voices_carry_the_same_facts`
- **VOICE-2:** The Message_Catalogue MUST render every fact of a message in each voice that shows it.
  Test: `voices_carry_the_same_facts`
- **VOICE-3:** The error messages MUST each state what happened, why, and what to do next.
  Test: `voices_carry_the_same_facts`
- **VOICE-4:** If `NO_COLOR` is set or output is not a terminal, the CLI MUST emit no color, animation, or box drawing.
  Test: `terminal_capabilities_are_respected`
- **VOICE-5:** If `HEXWARD_REDUCED_MOTION` is set, the CLI MUST show no animation.
  Test: `terminal_capabilities_are_respected`
- **VOICE-6:** If screen-reader mode is set, the CLI MUST use the `plain` voice, words instead of glyphs, and no animation.
  Test: `terminal_capabilities_are_respected`
- **VOICE-7:** The CLI MUST accept `--json` on every command that reports a result, and emit output matching a published schema; the protocol commands `mcp`, `hook`, and `daemon` and interactive `watch` are exempt, and `watch --plain` serves scripts instead.
  Check: inspection, in the review of #87.
- **VOICE-8:** The CLI MUST start a progress animation no sooner than 300ms after it begins waiting on an operation.
  Check: inspection, in the review of #87.
- **VOICE-9:** The CLI MUST name each command by the plain name in [the experience guide's command table](../experience.md#commands) and accept its themed alias as the same command ([identity](../decisions/identity.md)).
  Check: inspection, in the review of #87.
- **VOICE-10:** While the local date in the system time zone is Samhain (31 October) or a full moon (a date whose local noon is within 12 hours of 6 January 2000 18:14 UTC plus (k + ½) × 29.530588853 days, for some integer k), and color is allowed and screen-reader mode is off, the CLI MUST show [the experience guide's](../experience.md#moons-and-sabbats) seasonal spinner color and reading lines only in the `familiar` and `ritual` voices, and MUST change no fact and no model-facing text.
  Check: inspection, in the review of #87.
- **VOICE-11:** The Message_Catalogue MUST render errors, approval and other decision prompts, protected-path notices, and secret-handling notices with no word from [the experience guide's themed vocabulary](../experience.md#4-vocabulary) and no themed command alias, in every voice, except the `true name` label on an approval's confirmation code ([identity](../decisions/identity.md)).
  Test: `voices_carry_the_same_facts`
- **VOICE-12:** While the voice is `quiet`, the Message_Catalogue MUST show only messages that need attention (errors, safety catches, and pending decisions).
  Test: `voices_carry_the_same_facts`
- **VOICE-13:** The CLI's help and completions MUST show each command's plain name first, followed by its themed alias ([identity](../decisions/identity.md)).
  Check: inspection, in the review of #87.

## Non-goals

- Themed text where a model reads, a program parses, or a person must act.

## Related decisions

- [identity](../decisions/identity.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, and VOICE-3, VOICE-4, VOICE-5, VOICE-6, and VOICE-10 open in the EARS form, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/voice.md).
- 2026-12-22: the property Checks name their planned property tests instead of design property numbers, because the correctness properties' rules move into the requirements, which now name each property test (#224); [the old text](https://github.com/vixygrey/hexward-mcp/blob/95c2293a597f3b566794813061f961f21bcd169c/docs/requirements/voice.md).
- 2026-12-23: VOICE-12 and VOICE-13 split out of VOICE-2 and VOICE-9; VOICE-8 says when its 300ms starts; and VOICE-10 and VOICE-11 give each bound a value or a link, because each requirement should hold one testable behaviour (#227); [the old text](https://github.com/vixygrey/hexward-mcp/blob/03901baf40b7f299c5e03a2c154c1f8a2f1322b8/docs/requirements/voice.md).
- 2027-01-01: the Checks name issues and tests instead of tasks, because tasks.md is retired (#218); [the old text](https://github.com/vixygrey/hexward-mcp/blob/316f76a9149cc50d49b6e619af574267e65ae25e/docs/specs/voice.md).
