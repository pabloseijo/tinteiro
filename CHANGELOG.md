# Changelog

## [0.3.0]

Phase 3 adds project lifecycle, history, comments, templates, archive exchange, command palette, and project discovery — all working locally without an account or server.

- Local project history using Git when available or content-addressed snapshots under `.tinteiro/history/`, with unified diffs and safe file restore (automatic `"Before restore"` snapshot).
- Version comparison: compare any two revisions or the working copy in text diff, and compile an older revision into an isolated build directory for side-by-side PDF comparison.
- Built-in MIT project templates (Blank, Article, Report, Beamer, CVPR-style) plus user templates under the configuration directory, with a **New project** dialog.
- Export compiled PDFs, export project sources as `.zip` archives, and import `.zip` projects with Zip Slip protection and symlink rejection.
- Anchored local project comments stored in `.tinteiro/comments.json` (never modifying `.tex` files) that re-anchor across line shifts and surrounding edits.
- Command palette (`Ctrl/Cmd+Shift+P`) backed by a central command registry with configurable keyboard shortcuts, conflict detection, and reset-to-default.
- **Find projects** scanner to discover existing LaTeX folders on disk (skipping hidden and dependency folders and directory symlinks) and add them in bulk.

The Windows installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.2.0]

Phase 2 focuses on daily writing with local parity for common LaTeX workflows. Windows x64 installers bundle Tectonic 0.17.0 and offline spell-checking dictionaries for English, Spanish and Galician.

- SyncTeX forward and inverse search between the editor and the PDF viewer.
- Project index and document outline following `\input` and `\include` in document order.
- Autocompletion for commands, `\ref`/`\label` keys, `\cite` keys from `.bib` files, `\includegraphics` and `\input`/`\include` paths.
- Project-wide search and replace with regex, case and whole-word options.
- Compile modes (draft, halt on first error, auto-compile on idle, recompile from scratch) and optional `latexmk` support (pdfLaTeX, XeLaTeX, LuaLaTeX) alongside Tectonic.
- Offline spell checking in English, Spanish and Galician (skipping LaTeX commands, math, labels and citations) with a per-project dictionary in `.tinteiro/dictionary.txt`.
- Word count (total and per section), hover preview for `\includegraphics` figures, and an **Insert** menu for tables, figures and symbols.

The Windows installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.1.0]

The first release of Tinteiro includes Windows x64 installers with Tectonic 0.17.0. The first compilation may download supporting TeX files.

- Open and manage a local project folder, choose the main document and send files to the system trash.
- Edit LaTeX in tabs with highlighting, folding, search, autosave and crash recovery.
- Compile with Tectonic and navigate from a diagnostic to its source line. The PDF preview preserves your position across recompilations when possible.
- Use the interface and documentation in Galician, Spanish or English. A first-project guide is included in the app for offline use.

The Windows installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.
