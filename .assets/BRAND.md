<!-- markdownlint-disable MD013 -->

# Hexward brand guide

Hexward is a room in **the estate**, the shared visual theme across [vixygrey](https://github.com/vixygrey)'s repositories.
Each project has its own glyph, room, and motif.
All of them share one palette, one type system, and one voice.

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

## Palette

| Role | Name | Hex |
| --- | --- | --- |
| Sky, top | Nightshade | `#14060B` |
| Sky, bottom | Wine | `#3D0716` |
| Silhouettes and ground | Ink | `#0B0306` |
| Accent: lit windows, rules, glows | Crimson | `#C2185B` |
| Petals and subtitles | Blossom | `#F4B6C2` |
| Titles, moon, candles | Bone | `#F6ECE4` |
| Body and tagline text | Mist | `#D9C3C8` |

The background is always a vertical gradient from Nightshade to Wine.
Crimson is the only saturated color, so keep it to small accents.
Blossom petals drift across every piece in small numbers: five or six, never a flurry.
The full terminal palette, with syntax and status colors, is Estate in [Hallow's `theme/palette.json`](https://github.com/vixygrey/hallow/blob/main/theme/palette.json).

## Typography

| Element | Typeface | Style |
| --- | --- | --- |
| Project name | Liberation Serif (fallback: Georgia, serif) | Regular, slight letter-spacing, Bone |
| Room title | Liberation Serif | Italic, wide letter-spacing, Blossom, lowercase |
| Tagline | Liberation Sans (fallback: sans-serif) | Regular, Mist |

A thin Crimson rule separates the room title from the tagline.

## Layout

- Text block on the left, motif on the right, ground band along the bottom in Ink.
- Keep the name and motif clear of the outer 40 px, because social previews get cropped at the edges in some places.
- One motif per project. Don't borrow another room's motif.

## Don't

- Add new colors, gradients, or drop shadows.
- Use emoji inside SVG text, because it can render as an empty box on GitHub. Draw a petal instead.
- Use real logos, characters, or other people's artwork in estate pieces.
- Stretch the masthead to fit a 2:1 slot; use the social preview there instead.
