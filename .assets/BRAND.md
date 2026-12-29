<!-- markdownlint-disable MD013 -->

# Hexward brand guide

Hexward is a room in **the estate**, the shared visual theme across [vixygrey](https://github.com/vixygrey)'s repositories.
Each project has its own glyph, room, and motif.
All of them share one palette, one type system, and one voice, set in the estate's [master guide](https://github.com/vixygrey/muniment/blob/main/.assets/BRAND.md).

## Identity

| | |
| --- | --- |
| **Name** | Hexward |
| **Room** | *the scrying room* |
| **Glyph** | 🔮 |
| **Hook** | Every line warded. |

**Motif.** The Hexward mark from [identity](../docs/decisions/identity.md), a unicursal hexagram sigil inside a hexagon with a crescent at its heart, glowing leaf green on the estate night.

**Why.** The scrying room is where Hexward reads code as it really is, and its wards, the project rules, keep an agent's edits inside their bounds.

## Assets

The artwork lives in `.assets/`, at the repository root.

| File | Size | Use |
| --- | --- | --- |
| `hexward-masthead.png` | 2400×600 (4:1, 2× density) | Top of the README |
| `social-preview.png` | 1280×640 (2:1) | Repository settings, social preview |
| `hexward-masthead.svg`, `social-preview.svg` | Sources | What `frame` draws |
| `sigil.svg` | Vector | The small mark, where the masthead would lose detail |

[Gildframe](https://github.com/vixygrey/gildframe) draws them with `gildframe frame --motif hexward-mcp`.
Redraw them, from the repository's root, with:

```sh
gildframe frame --motif hexward-mcp --name Hexward --room "the scrying room" --tagline "Every line warded." > .assets/hexward-masthead.svg
gildframe frame --motif hexward-mcp --name Hexward --room "the scrying room" --tagline "Every line warded." --png > .assets/hexward-masthead.png
gildframe frame --size social --motif hexward-mcp --name Hexward --room "the scrying room" --tagline "Every line warded." > .assets/social-preview.svg
gildframe frame --size social --motif hexward-mcp --name Hexward --room "the scrying room" --tagline "Every line warded." --png > .assets/social-preview.png
```

Use the PNGs, not the SVGs, in READMEs, because SVG text depends on the viewer's installed fonts.

## Voice

- The GitHub description starts with the glyph, then the hook, then a plain sentence saying what the project is.
- Keep it dry and witty rather than edgy: "unholy by night," not horror.
- The theme never hides technical facts. Commands, APIs, errors, and machine-readable output stay plain.
- Hexward's voice, vocabulary, and status glyphs live in [The Book of Shadows](../docs/experience.md), and the [identity rules](../docs/identity-rules.md) decide where the theme may appear.
- Errors, approval prompts, safety notices, and everything a model reads stay plain in every voice.

## Palette, typography, and layout

The artwork's palette, typography, layout, and what not to do live only in the estate's [master guide](https://github.com/vixygrey/muniment/blob/main/.assets/BRAND.md).
Don't copy them here, so they can't drift.
The full terminal palette, with syntax and status colors, is Estate in [Hallow's `theme/palette.json`](https://github.com/vixygrey/hallow/blob/main/theme/palette.json).
