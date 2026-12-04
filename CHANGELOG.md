# Changelog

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
