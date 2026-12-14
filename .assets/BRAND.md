<!-- markdownlint-disable MD013 -->

# Hexward brand guide

Hexward is a room in **the estate**, the shared visual theme across [vixygrey](https://github.com/vixygrey)'s repositories.
Each project has its own glyph, room, and motif.
All of them share one palette, one type system, and one voice, set in the estate's [master guide](https://github.com/vixygrey/vixygrey/blob/main/.assets/BRAND.md).

## Identity

| | |
| --- | --- |
| **Name** | Hexward |
| **Room** | *the wards* |
| **Glyph** | 🔮 |
| **Hook** | Every line warded. |

**Motif.** The Hexward mark from [ADR-0030](../docs/decisions/0030-full-occult-identity.md), a unicursal hexagram sigil inside a hexagon with a crescent at its heart, glowing crimson on the estate night.

**Why.** Hexward's wards are its project rules, which keep an agent's edits inside their bounds.

## Assets

The artwork lives in `.assets/`, at the repository root.

| File | Size | Use |
| --- | --- | --- |
| `hexward-masthead.png` | 2400×600 (4:1, 2× density) | Top of the README |
| `social-preview.png` | 1280×640 (2:1) | Repository settings, social preview |
| `hexward-masthead.svg`, `social-preview.svg` | Sources | Editable artwork |
| `sigil.svg` | Vector | The small mark, where the masthead would lose detail |

Render the sources with `rsvg-convert -w 2400 -h 600 .assets/hexward-masthead.svg -o .assets/hexward-masthead.png` and `rsvg-convert -w 1280 -h 640 .assets/social-preview.svg -o .assets/social-preview.png`, with Liberation Serif and Liberation Sans installed.
Use the PNGs, not the SVGs, in READMEs, because SVG text depends on the viewer's installed fonts.

## Voice

- The GitHub description starts with the glyph, then the hook, then a plain sentence saying what the project is.
- Keep it dry and witty rather than edgy: "unholy by night," not horror.
- The theme never hides technical facts. Commands, APIs, errors, and machine-readable output stay plain.
- Hexward's voice, vocabulary, and status glyphs live in [The Book of Shadows](../docs/experience.md), and the [identity rules](../AGENTS.md#identity-rules) decide where the theme may appear.
- Errors, approval prompts, safety notices, and everything a model reads stay plain in every voice.

## Palette, typography, and layout

The artwork's palette, typography, layout, and what not to do live only in the estate's [master guide](https://github.com/vixygrey/vixygrey/blob/main/.assets/BRAND.md).
Don't copy them here, so they can't drift.
The full terminal palette, with syntax and status colors, is Estate in [Hallow's `theme/palette.json`](https://github.com/vixygrey/hallow/blob/main/theme/palette.json).
