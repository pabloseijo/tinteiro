# Design

Tinteiro should feel like a quiet, well-made scientific instrument: calm surfaces, a single restrained accent, and typography doing most of the work. The name means "inkwell", so the palette is built from ink and paper.

## Principles

- **One accent.** A deep petrol teal is used for the primary action, selection, the active tab and links. Everything else is neutral.
- **Paper and ink, not screen white.** Light mode uses warm off-white surfaces and blue-black text. Dark mode uses blue-black surfaces, never pure black.
- **Flat and precise.** No gradients, glass effects, glows or decorative shadows. Hierarchy comes from spacing, weight and 1 px borders. Radii are small (4 px controls, 6 px panels).
- **Quiet motion.** Transitions under 120 ms, only for state changes. Nothing animates while the user types.
- **Content first.** Chrome stays low-contrast so the text and the PDF carry the weight.

## Colour tokens

Both themes are defined as CSS custom properties. The app follows the operating system by default and offers a manual Light / Dark / System switch, remembered between sessions.

| Token | Light | Dark | Use |
|---|---|---|---|
| `--bg` | `#F6F4EF` | `#0F141B` | Window background |
| `--panel` | `#EFEDE7` | `#151B24` | Side panels, toolbars |
| `--editor` | `#FCFBF8` | `#121820` | Editor surface |
| `--border` | `#DDD9D0` | `#2A3340` | 1 px dividers |
| `--text` | `#1B2230` | `#E4E8EE` | Primary text |
| `--text-muted` | `#566073` | `#9AA5B5` | Secondary text, labels |
| `--accent` | `#1F6F78` | `#4FB0B8` | Primary button, active tab, focus ring |
| `--on-accent` | `#FFFFFF` | `#0B1A1C` | Text on accent fills |
| `--accent-soft` | `#DCEBEC` | `#17353A` | Hover and selected backgrounds |
| `--selection` | `#CFE3E4` | `#1F4A50` | Text selection |
| `--link` | `#17606A` | `#6CC3CA` | Links, clickable log entries |
| `--error` | `#B3402A` | `#F08A73` | Errors |
| `--warning` | `#8F5E0E` | `#E0AE5A` | Warnings |
| `--info` | `#2F6690` | `#7FB0DD` | Information |
| `--success` | `#2E7451` | `#6CC49A` | Successful compilation |

Contrast was computed against WCAG 2.x: all text pairs reach at least 5.4:1 in both themes, and the accent reaches at least 5.6:1 against the editor surface. Any change to a token must keep text at 4.5:1 or better and interface outlines at 3:1 or better.

The recompile button is a filled `--accent` button with `--on-accent` text. Semantic colours are never the only signal: errors and warnings also carry an icon and a label.

## Typography

- **Interface:** the system UI font stack, for native rendering and zero download cost.
- **Editor and log:** a monospaced font with ligatures off by default; JetBrains Mono (SIL Open Font License) is bundled, with the system monospace as fallback.
- Sizes follow a small scale (12, 13, 14, 16, 20 px). Interface text is 13 px; the editor defaults to 14 px.

## The PDF in dark mode

The page itself stays white, as it will print. The area around it takes `--bg`. An optional "dim pages" setting lowers the page brightness without inverting colours, so figures stay faithful.

## Icons

A single consistent outline set, 16 px at a 1.5 px stroke, licensed for redistribution and listed with its licence in the repository. No icons are copied from other editors.
