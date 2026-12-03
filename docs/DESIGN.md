# Design

Tinteiro should feel like a calm, precise scientific tool: quiet surfaces, one accent colour, and typography doing most of the work. The layout follows the workflow LaTeX users already know from web editors, so nothing has to be relearned.

## Principles

- **One accent.** Blue marks the primary action, the active tab, selection and links. Everything else is neutral.
- **Flat and precise.** No gradients, glass effects, glows or decorative shadows. Hierarchy comes from surface tone, spacing, weight and 1 px borders. Radii are small: 4 px for controls, 6 px for panels and menus.
- **Quiet motion.** Transitions last under 120 ms and only mark state changes. Nothing animates while the user types or while the PDF reloads.
- **Content first.** Chrome stays low in contrast, so the source and the PDF carry the weight.
- **Colour is never the only signal.** Every status has an icon and a text label as well.

## Colour

The palette is [Catppuccin](https://github.com/catppuccin/palette) (MIT): **Latte** for the light theme and **Mocha** for the dark theme. It is an established palette designed for editors, with matching light and dark flavours and syntax colours that work together.

Tokens come in three layers:

1. **Palette:** Catppuccin's named colours (`base`, `mantle`, `crust`, `blue`…), used only inside `src/styles/tokens.css`.
2. **Semantic tokens:** the CSS custom properties defined in `tokens.css` (`--editor`, `--text-muted`, `--accent`…). This file is the single source of truth for values.
3. **Components:** use semantic tokens only, never hex values or palette names.

| Semantic token | Catppuccin colour | Role |
|---|---|---|
| `--bg` | crust | Window chrome: top bar, rail |
| `--panel` | mantle | Side panels, toolbars, PDF backdrop |
| `--editor` | base | Editor and dialogs |
| `--border` / `--border-strong` | surface0 / surface1 | Dividers / control outlines |
| `--text` | text | Primary text |
| `--text-muted` | subtext1 (Latte), subtext0 (Mocha) | Labels, secondary text |
| `--text-faint` | overlay1 (Latte), overlay0 (Mocha) | Disabled text, placeholders |
| `--accent`, `--link` | blue | Primary button, active state, focus ring, links |
| `--on-accent` | white (Latte), crust (Mocha) | Text on accent fills |
| `--error` / `--warning` / `--info` / `--success` | red / yellow / sapphire / green | Status icons and markers |
| `--syntax-*` | mauve, blue, maroon (Latte) or peach (Mocha), teal, overlay2, overlay1, red | Editor highlighting |

The theme follows the operating system by default. A Light / Dark / System switch in the top-bar menu overrides it and is remembered. The `data-theme` attribute is set on `<html>` before the first paint, so the window never flashes the wrong theme.

### Accessibility

`npm run check:contrast` verifies every text pair against WCAG 2.x and runs in CI.

- Mocha meets AA for all text except code comments, which are deliberately quieter (4.4:1 in Mocha, 2.8:1 in Latte).
- Latte's blue reaches 4.34:1 on its base colour. Links therefore carry an underline, and their floor is 4.3:1 in the light theme only.
- Latte's yellow and green are too light to be read as text. Warning and success colours are used for icons, gutter markers and badge backgrounds; the words next to them use `--text`.

## Typography

- **Interface:** the system UI font stack. It renders natively and costs nothing to load. Base size 13 px.
- **Editor and log:** JetBrains Mono (SIL Open Font License), bundled, with the system monospace as fallback. Ligatures are off by default. Base size 14 px, line height 1.5.
- **Scale:** 11, 12, 13, 14, 16 and 20 px. Weights: 400 and 600 only.

## Layout

The editor screen has four regions, left to right:

1. **Rail** (44 px, `--bg`): icon buttons for Files, Search, History and Comments at the top, and Settings at the bottom. The active icon gets an accent bar on its left edge.
2. **Sidebar** (default 260 px, resizable from 180 to 480 px, collapsible):
   - The file tree, with a toolbar for new file, new folder, import and collapse all.
   - Under it, a collapsible **File outline** listing the document sections.
3. **Editor** (flexible):
   - A 34 px tab row. The active tab has an accent underline, and a dot replaces the close icon when the file has unsaved changes.
   - The source fills the rest.
   - Compile diagnostics appear as gutter markers.
4. **PDF** (flexible; the splitter keeps its ratio):
   - The toolbar holds, from the left:
     - **Recompile**: a split button whose menu holds auto compile, compile mode, halt on first error and recompile from scratch.
     - **Logs**, with a badge counting errors.
     - **Download PDF**.
     - On the right: page `n / N`, zoom out, a zoom preset menu (fit width, fit page, 50–400 %) and zoom in.
   - Opening the logs replaces the PDF view with the log panel. The PDF stays loaded underneath.

The splitter between editor and PDF carries two small arrow buttons: go from the source to its place in the PDF, and from the PDF to its source line (SyncTeX).

The **top bar** (40 px, `--bg`) has:

- On the left, the menu button and a Home button that returns to the project list.
- In the centre, the project name and the main file.
- On the right, History and a compile-time readout ("Compiled in 3.2 s").

The **project list** is the start screen:

- A left column with **New project** (blank, from template, or by importing a zip) and the filters All, Recent and Pinned.
- A searchable table with the columns name, location, last modified and actions: open, show in file manager, pin, and remove from list.
- Removing a project from the list never deletes files.

## The PDF in dark mode

The page itself stays white, as it will print, and the area around it takes `--panel`. An optional "dim pages" setting lowers the page brightness without inverting colours, so figures stay faithful.

## Icons

[Lucide](https://lucide.dev) (ISC licence), outline style, 16 px with a 1.5 px stroke, credited in `THIRD_PARTY_NOTICES.md`. No icons are copied from other editors.
