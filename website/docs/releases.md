---
title: "Release notes"
---

## 0.10.5

This release adds **one-click updates**: when a new version exists, an Install button downloads and installs it (versions up to 0.10.4 need one last manual install). **Recompile** with Tectonic keeps the table of contents and references, the macOS app is no longer reported as damaged, and the first compile shows the TeX packages being downloaded. Opening a project shows its main file, and small windows no longer cut off buttons.

See [Tinteiro 0.10.5 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.10.5) for installers, checksums and release notes.

## 0.10.4

This release adds **Cycle binomial command** (`\binom` → `\dbinom` → `\tbinom`) and **Wrap or cycle brace/line annotation** (`\overbrace` → `\underbrace` → `\overline` → `\underline`), **Delete current LaTeX table row** and **Toggle trailing `\\` on current LaTeX table row**, and **Remove redundant BibTeX url fields when doi is present** with **Toggle % comments on enclosing LaTeX environment**.

See [Tinteiro 0.10.4 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.10.4) for installers, checksums and release notes.

## 0.10.3

This release adds **Cycle `\limits` / `\nolimits` on big math operator** and **Cycle fraction command** (`\frac` → `\dfrac` → `\tfrac` → `\cfrac`), **Clear current LaTeX table cell** and **Insert empty LaTeX table row below**, and **Normalize BibTeX month fields to standard macros** (`jan`..`dec`) with **Cycle enclosing list environment** (`itemize` → `enumerate` → `description`).

See [Tinteiro 0.10.3 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.10.3) for installers, checksums and release notes.

## 0.10.2

This release adds **Insert or cycle math spacing** (`\,` → `\:` → `\;` → `\quad` → `\qquad` → `\!`) and **Toggle Greek letter case / variant** (`\delta` ↔ `\Delta`, `\phi` → `\Phi` → `\varphi`), **Toggle `\textbf` on LaTeX table header row** and **Insert `\midrule` / `\hline` below current table row**, and **Copy all unique `\label` keys in this file** with **Toggle `\centering` in enclosing figure/table**.

See [Tinteiro 0.10.2 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.10.2) for installers, checksums and release notes.

## 0.10.1

This release adds **Cycle set/logic operator** (`\in` → `\notin` → `\subset`…, `\forall` → `\exists`…) and **Wrap or cycle `\sqrt{…}` → `\sqrt[n]{…}`**, **Move current LaTeX table row up / down** (respecting horizontal rules), and **Wrap or cycle theorem environment** (`theorem` → `lemma` → `proposition` → `corollary`…) with **Copy all unique citation keys in this file**.

See [Tinteiro 0.10.1 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.10.1) for installers, checksums and release notes.

## 0.10.0

This release adds **Upgrade or cycle LaTeX dots** (`...` → `\dots` → `\cdots` → `\ldots` → `\vdots` → `\ddots`) and **Toggle display math delimiters** (`\[…\]` ↔ `$$…$$`), **Move current LaTeX table column left / right** (updating the `tabular` column spec), and **Insert or wrap selection in `\begin{cases}`** with **Sort `\item` entries in enclosing LaTeX list** (asc / desc, supporting multi-line items).

See [Tinteiro 0.10.0 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.10.0) for installers, checksums and release notes.

## 0.9.9

This release adds **Wrap or cycle math accent** (`\hat` → `\tilde` → `\bar` → `\vec`…) and **Insert or cycle big math operator** (`\sum` → `\prod` → `\int`…), **Copy LaTeX table as Markdown** and **Cycle current table column alignment** (`l` → `c` → `r`), **Cycle figure/table float placement** (`[htbp]` → `[t]` → `[b]` → `[p]` → `[H]`) and **Remove duplicate `\usepackage` lines in preamble**, plus **Protect uppercase acronyms in BibTeX titles** and **Normalize BibTeX page ranges** (`10-20` → `10--20`).

See [Tinteiro 0.9.9 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.9.9) for installers, checksums and release notes.

## 0.9.8

This release adds **Upgrade or cycle math relation / arrow** (`<=` → `\le` → `\ge`, `->` → `\to` → `\Rightarrow`) and **Toggle `\displaystyle` in inline math**, **Strip noisy BibTeX fields** (`abstract`, `file`, `keywords`, `urldate`…) and **Normalize BibTeX DOI fields** (strip `https://doi.org/`), and **Toggle `\item` prefix on selected lines** with **Copy document outline as Markdown list**.

See [Tinteiro 0.9.8 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.9.8) for installers, checksums and release notes.

## 0.9.7

This release adds **Wrap or cycle math font** (`\mathbf` → `\mathcal` → `\mathbb` → `\mathfrak`…) and **Convert `*` to `\cdot` / toggle `\cdot` ↔ `\times`**, **Copy LaTeX table as CSV** and **Upgrade `\hline` table to `booktabs`**, and **Wrap URL in `\url{…}` / toggle `\url` ↔ `\href`** with **Wrap or cycle text style** (`\emph` → `\textbf` → `\textit` → `\texttt` → `\underline` → `\textsc`).

See [Tinteiro 0.9.7 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.9.7) for installers, checksums and release notes.

## 0.9.6

This release adds **Wrap or cycle math text** (`\text` → `\mathrm` → `\operatorname`) and **Auto-slash math functions** (`sin` → `\sin`, `log` → `\log`), **Sort LaTeX table rows by current column** (asc / desc) and **Reverse selected lines**, and **Insert non-breaking space (`~`) before `\ref`/`\cite`** with **Convert hyphens to typographic dashes (`--`/`---`)**.

See [Tinteiro 0.9.6 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.9.6) for installers, checksums and release notes.

## 0.9.5

This release adds **Format paragraph with one sentence per line** and **Normalize whitespace**, **Cycle `\cite` variant** (`\cite` → `\citep` → `\citet` → `\parencite` → `\textcite` → `\autocite`) and **Cycle `\ref` variant** (`\ref` → `\eqref` → `\cref` → `\Cref` → `\autoref` → `\pageref`), **Swap math subscript and superscript** (`_a^b` ↔ `^b_a`), and **Insert `\footnote{…}`**.

See [Tinteiro 0.9.5 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.9.5) for installers, checksums and release notes.

## 0.9.4

This release adds **Cycle matrix environment** (`pmatrix` → `bmatrix` → `Bmatrix` → `vmatrix` → `Vmatrix` → `matrix`) and **Toggle inline math delimiters** (`$…$` ↔ `\(…\)`), **Convert Unicode accents to LaTeX macros** and **Convert LaTeX accent macros to Unicode**, and **Jump to next / previous section heading** with wrap-around.

See [Tinteiro 0.9.4 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.9.4) for installers, checksums and release notes.

## 0.9.3

This release adds **Convert `a/b` fraction to `\frac{a}{b}`** and **LaTeX-aware UPPERCASE / lowercase transforms**, **Remove duplicate lines in selection** and **Collapse consecutive blank lines**, and **Unwrap enclosing LaTeX command** (`\textbf{foo}` → `foo`, `\textcolor{red}{text}` → `text`).

See [Tinteiro 0.9.3 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.9.3) for installers, checksums and release notes.

## 0.9.2

This release adds **Sort and deduplicate keys in `\cite{…}`** and **Remove duplicate BibTeX entries**, **Join lines** and **Duplicate line or selection**, and **Insert dated `% TODO` comment** with **Jump to next TODO / FIXME** navigation.

See [Tinteiro 0.9.2 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.9.2) for installers, checksums and release notes.

## 0.9.1

This release adds **Duplicate LaTeX table row** and **Transpose LaTeX table** (swapping rows and columns while preserving `booktabs`), **Cycle math environment** (`equation` → `align` → `gather` → `multline` and `\[…\]` → `equation`), **Escape LaTeX special characters**, and **Sort `\usepackage` declarations in preamble** (keeping `hyperref` and `cleveref` last).

See [Tinteiro 0.9.1 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.9.1) for installers, checksums and release notes.

## 0.9.0

This milestone release adds **Convert CSV / TSV selection to LaTeX table** (auto-aligned `booktabs` with inferred numeric columns), **Extract selection to `\input{…}` file** (creates the `.tex` file from your selection and inserts `\input{…}`), and **Rename `\label{…}` and all references** atomically across `\label`, `\ref`, `\eqref`, `\cref`, `\autoref`, and `\pageref`.

See [Tinteiro 0.9.0 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.9.0) for installers, checksums and release notes.

## 0.8.9

This release adds **Reflow paragraph (wrap at 80 columns)** and **Strip LaTeX comments (`%`)** (preserving `\%` and `verbatim`/`lstlisting`/`minted`), **Insert & Delete LaTeX table column** across `tabular`/`tabularx`/`longtable`/`array` environments, and **Cycle LaTeX delimiter size** (`\left`/`\right`, `\bigl`…`\Biggl`).

See [Tinteiro 0.8.9 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.8.9) for installers, checksums and release notes.

## 0.8.8

This release adds **Promote / Demote LaTeX section level** and **Convert lines to list / toggle `itemize` ↔ `enumerate`**, **Convert Markdown to LaTeX** (headings, lists, code blocks, bold, italic, links while preserving math), and **Copy as plain text (strip LaTeX)** with a word-count confirmation toast.

See [Tinteiro 0.8.8 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.8.8) for installers, checksums and release notes.

## 0.8.7

This release adds **Format and sort BibTeX entries** (aligned fields, sorted by citation key, preserving `@string`/`@preamble`), **Insert smart `\label{prefix:slug}`** from section headings, captions, and enclosing environments, **Unwrap enclosing LaTeX environment**, and a **clickable status bar `Ln X, Col Y` button** to open Go to Line (`Ctrl/Cmd+G`).

See [Tinteiro 0.8.7 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.8.7) for installers, checksums and release notes.

## 0.8.6

This release adds **Select enclosing LaTeX environment** (progressive body → full block selection), **Convert quotes to LaTeX (`` ``…'' ``)** and **Transform selection to Title Case** (preserving LaTeX commands), and **Align LaTeX table columns (`&`)** in the Command Palette.

See [Tinteiro 0.8.6 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.8.6) for installers, checksums and release notes.

## 0.8.5

This release adds **Toggle starred environment / section (`*`)** (`equation` ↔ `equation*`, `\section` ↔ `\section*`), **Switch inline / display math (`$` ↔ `\[…\]`)** in the Command Palette, and **Jump to matching `\begin` / `\end` (`Ctrl/Cmd+M`)** for fast navigation across nested LaTeX environments.

See [Tinteiro 0.8.5 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.8.5) for installers, checksums and release notes.

## 0.8.4

This release adds a **Wrap in LaTeX environment** modal (`Ctrl/Cmd+Shift+E`) with auto-indentation and curated environment suggestions, smooth **`Ctrl/Cmd+Wheel` PDF zooming** with **Zoom in/out**, **Rotate 90°**, **Two-page spread**, and **Find in PDF** commands in the Command Palette, and **live duplicate `\label` warnings** across the project.

See [Tinteiro 0.8.4 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.8.4) for installers, checksums and release notes.

## 0.8.3

This release adds a **right-click context menu on editor tabs** (**Close**, **Close others**, **Close all**, **Copy relative path**) plus middle-click close, **Sort selected lines**, **Trim trailing whitespace**, and **Insert today's date (`YYYY-MM-DD`)** commands in the Command Palette, and **live inline warnings for unresolved `\ref` labels and `\cite` keys**.

See [Tinteiro 0.8.3 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.8.3) for installers, checksums and release notes.

## 0.8.2

This release adds **label & include hover previews with `Ctrl/Cmd+Click` navigation** across `\ref`/`\eqref`/`\cref` and `\input`/`\include`, a **Go to Line modal (`Ctrl/Cmd+G`)**, **85+ LaTeX math symbol & operator autocompletions** with Unicode glyph previews, and **Fold all / Unfold all sections** commands in the Command Palette.

See [Tinteiro 0.8.2 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.8.2) for installers, checksums and release notes.

## 0.8.1

This release adds 2-space **`Tab` / `Shift+Tab` indentation** in the editor, **live BibTeX citation hover tooltips** when hovering over keys inside `\cite`, `\parencite`, `\textcite`, and related citation commands, **Fit width**, **Fit page**, and **Dim page** commands in the Command Palette, and KaTeX bundle code-splitting for faster startup.

See [Tinteiro 0.8.1 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.8.1) for installers, checksums and release notes.

## 0.8.0

This release adds **Quick Section Jump** (`Ctrl/Cmd+Shift+O`) to search and jump across your project's full LaTeX outline, curated **environment & package autocompletions** inside `\begin{…}`, `\end{…}`, and `\usepackage{…}`, and **Recompile from scratch**, **Download PDF**, and **Export project as ZIP** actions in the Command Palette.

See [Tinteiro 0.8.0 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.8.0) for installers, checksums and release notes.

## 0.7.4

This release adds a fuzzy **Quick File Switcher** (`Ctrl/Cmd+P`) across all files in the open project, **matching bracket & active-line highlighting** tuned for both Catppuccin Latte and Mocha, and keyboard **Next / Previous Compiler Error** navigation (`F8` / `Shift+F8`) to jump straight to error lines across files.

See [Tinteiro 0.7.4 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.7.4) for installers, checksums and release notes.

## 0.7.3

This release adds **persisted editor font-size zoom** (`Ctrl/Cmd+=`, `Ctrl/Cmd+-`, `Ctrl/Cmd+0` and compact status-bar controls from `11px` to `24px`), **90° PDF page rotation** in the viewer toolbar with aligned SyncTeX coordinates, and a **distraction-free Focus Mode** (`Ctrl/Cmd+\`) that collapses the sidebar and rail to give the editor and PDF preview 100% of the window width.

See [Tinteiro 0.7.3 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.7.3) for installers, checksums and release notes.

## 0.7.2

This release adds a one-click **Download PDF** button directly in the PDF viewer toolbar, **live KaTeX math hover tooltips** when hovering over inline or display formulas in Source mode, and a per-project **Word Wrap toggle** (`Wrap: On / Off`) in the editor status bar.

See [Tinteiro 0.7.2 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.7.2) for installers, checksums and release notes.

## 0.7.1

This release adds a **bottom editor status bar** with live cursor line/column, selection count, and **LaTeX-aware word & character counts** (ignoring preamble, comments, citations, and raw commands while tracking math expressions separately), **smart `\item` list continuation** on `Enter` (auto-continuing items and exiting cleanly on empty items), and **drag-and-drop figure insertion** (drop PNG, JPEG, WebP, or PDF files onto the editor to save them in `figures/` and insert a `\begin{figure}` block at the drop position).

See [Tinteiro 0.7.1 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.7.1) for installers, checksums and release notes.

## 0.7.0

This release introduces the new **Tinteiro fountain-pen logo & desktop icons** and a comprehensive **UX & visual design polish pass** across both Catppuccin Latte and Mocha themes (slim scrollbars, elevated modals with backdrop blur, refined buttons/tabs/tables, and crisp PDF page shadows). It also adds **clipboard image pasting** (`Ctrl/Cmd+V` saves PNG/JPEG/WebP into `figures/` and inserts a `\begin{figure}` block), **DOI → BibTeX quick import** in the Reference Library, and a **two-page spread toggle** in the PDF viewer.

See [Tinteiro 0.7.0 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.7.0) for installers, checksums and release notes.

## 0.6.2

This release adds **Upload files…** in the project file tree to import images and assets without overwriting, a **categorized searchable LaTeX symbol picker** with 76 math and Greek symbols accessible from the toolbar (`Ω`), and an **on-demand update checker** in Preferences with zero telemetry.

See [Tinteiro 0.6.2 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.6.2) for installers, checksums and release notes.

## 0.6.1

This release adds an Overleaf-style **formatting toolbar** and keyboard shortcuts (`Ctrl/Cmd+B`, `Ctrl/Cmd+I`, `Ctrl/Cmd+E`, `Ctrl/Cmd+/`) to the LaTeX editor, an **interactive visual table builder** with column alignment, `booktabs` support and live LaTeX preview, and **text search** inside the PDF viewer with match counting and page navigation.

See [Tinteiro 0.6.1 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.6.1) for installers, checksums and release notes.

## 0.6.0

This release upgrades the pure-Rust **FastTeX** engine with mixed-font inline text, stacked fractions, numbered equations, nested lists, vector tables, native JPEG images, BibTeX citation numbering and Beamer frames. It registers native `tinteiro://` OS deep links so Share, Cloud Vault, and **Open in Tinteiro** template links open directly inside the desktop app, adds visual page thumbnails to the Templates Gallery in both the app and `/templates/`, and ships official installers for Windows (`.exe`/`.msi`), macOS (`.dmg`), and Linux (`.deb`/`.AppImage`).

See [Tinteiro 0.6.0 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.6.0) for installers, checksums and release notes.

## 0.5.1

This release accelerates LaTeX compilation, adds zero-account multi-device project sync, introduces a LaTeX templates gallery, and hardens the entire codebase. Tectonic now reuses warm intermediate workspaces and skips redundant reruns when only body text changes, and a new pure-Rust **FastTeX** engine compiles simple drafts to PDF in milliseconds. **Cloud Vault** lets you link multiple computers with a client-side encrypted Vault link (no accounts or passwords) so your projects appear everywhere. A dedicated **Templates** gallery inside the app and on `/templates/` offers 12 original MIT templates across 6 categories with search, previews and one-click project creation, alongside 22 security, sync and stability fixes.

See [Tinteiro 0.5.1 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.5.1) for installers, checksums and release notes.

## 0.5.0

This release adds end-to-end encrypted collaboration that works even when co-authors are offline, zero-credential per-project display-name cookies, a source-preserving visual editor mode, and offline documentation Q&A. **Share** uploads an encrypted CRDT room (`yrs` + `XChaCha20-Poly1305`) to a `tinteiro-sync` server so invited co-authors can open, edit, comment and sync at any time, seeing live remote cursors when online together. Entering a shared project prompts only for a display name saved locally per project (no accounts or emails), while optional institutional `policy.json` files preconfigure university labs. A **Source / Visual** toggle renders headings, formatting, figures and `KaTeX` math inline with zero-byte drift and cursor-reveal raw editing. **Ask the guides** searches the bundled documentation offline in English, Spanish and Galician with verbatim section citations.

See [Tinteiro 0.5.0 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.5.0) for installers, checksums and release notes.

## 0.4.0

This release turns the project list into a full local workspace and adds a shared reference library. You can archive projects, organise them with tags, sort by last change or title, select multiple projects for bulk archive/tagging/export, duplicate projects, and distinguish imported copies. **Trash** separates Projects and References with counts, restores records, confirms permanent deletion while distinguishing list removal from deleting external folders on disk, and offers a configurable 30-day retention policy. **Reference library** imports and exports BibTeX, disambiguates duplicate keys, refreshes from a Zotero `.bib` export, and inserts `\cite{}` directly into the editor while keeping project bibliographies independent. A unified **Preferences** dialog consolidates theme, language, autosave, default LaTeX engine, trash retention and documentation links, and **New project** expands to seven MIT templates with live previews and local folder import.

See [Tinteiro 0.4.0 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.4.0) for installers, checksums and release notes.

## 0.3.0

This release adds local project lifecycle and review tools. A **History** panel tracks commits in Git projects or local snapshots under `.tinteiro/history/`, shows unified diffs, restores files safely, and compares revisions side by side in text or compiled PDF. **New project** creates projects from built-in MIT templates (Blank, Article, Report, Beamer, CVPR-style) or your own local templates. Projects can be exported as `.zip` or PDF and imported from `.zip` archives. Local **Comments** anchor to quotes in `.tinteiro/comments.json` without touching `.tex` files. A **Command palette** (`Ctrl/Cmd+Shift+P`) runs actions and lets you rebind shortcuts with conflict detection, and **Find projects** scans a folder on disk to add existing LaTeX projects in bulk.

See [Tinteiro 0.3.0 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.3.0) for installers, checksums and release notes.

## 0.2.0

This release is about writing. The editor completes commands, labels, citations and file paths, and finds and replaces across the whole project. A document outline follows your included files, and SyncTeX jumps between the source and the PDF in both directions. Spell checking works offline in English, Spanish and Galician, with a word list for each project. The menu shows a word count, total and per section. Hovering over `\includegraphics` previews the figure, and **Insert** adds tables, figures and symbols. Compilation can run on save or when you stop typing, and it can use latexmk with an installed TeX distribution.

See [Tinteiro 0.2.0 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.2.0) for installers, checksums and release notes.

## 0.1.0

The first release brings a local project tree, a LaTeX editor, Tectonic compilation with a log and clickable errors, and a PDF preview that preserves position across successful builds. The Windows x64 installers include Tectonic. Windows may show a SmartScreen warning because the installers are unsigned.

See [Tinteiro 0.1.0 on GitHub](https://github.com/pabloseijo/tinteiro/releases/tag/v0.1.0) for installers, checksums and release notes.
