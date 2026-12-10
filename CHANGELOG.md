# Changelog

## [0.10.5]

This release lets Tinteiro update itself, fixes Tectonic recompiles and makes the macOS app open on Apple Silicon.

- **One-click updates:** when a new version exists, an Install button downloads it, checks its signature, installs it and restarts. The startup check can be turned off in Preferences. Versions up to 0.10.4 need one last manual install.
- **Recompile keeps the contents and references:** every Tectonic compile is now a full run. The quick pass lost the table of contents and turned references into `??`.
- **macOS:** the app is no longer reported as damaged, and `install.sh` installs it with one command.
- **Download progress:** the first compile shows how many TeX packages have been fetched.
- **Interface:** opening a project shows its main file, and at small window sizes the toolbars, dialogs and project list no longer cut off their buttons.

The desktop installers carry no paid developer signature. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.10.4]

This release adds binomial command cycling (`\binom` → `\dbinom` → `\tbinom`), horizontal brace/line annotation wrapping and cycling (`\overbrace` → `\underbrace` → `\overline` → `\underline`), deleting the current LaTeX table row, toggling the trailing `\\` row break, removing redundant BibTeX `url` fields when a `doi` is present, and toggling `%` comments across the enclosing LaTeX environment in the Command Palette across Windows, macOS, and Linux.

- **Cycle binomial commands & Wrap or cycle brace annotations:** Cycles `\binom` → `\dbinom` → `\tbinom` under or enclosing the cursor, and wraps selections in `\overbrace{…}` or cycles `\overbrace` → `\underbrace` → `\overline` → `\underline` → unwrapped.
- **Delete table row & Toggle trailing row break:** Deletes the current row inside the enclosing LaTeX table, and toggles the trailing `\\` on the current row while preserving indentation and trailing `%` comments.
- **Strip redundant BibTeX URLs & Toggle environment comments:** Removes `url` fields from BibTeX entries that already have a non-empty `doi`, and toggles `% ` line comments across the entire enclosing `\begin{…} … \end{…}` environment (never `document`).

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.10.3]

This release adds `\limits`/`\nolimits` cycling on big math operators, fraction command cycling (`\frac` → `\dfrac` → `\tfrac` → `\cfrac`), clearing the current LaTeX table cell, inserting an empty table row below, BibTeX `month` field normalization (`jan`..`dec`), and enclosing list environment cycling (`itemize` → `enumerate` → `description`) in the Command Palette across Windows, macOS, and Linux.

- **Toggle `\limits`/`\nolimits` & Cycle fraction commands:** Cycles `\limits` / `\nolimits` on big math operators (`\sum`, `\prod`, `\int`, `\lim`, `\bigcup`, etc.) and cycles fraction commands (`\frac` → `\dfrac` → `\tfrac` → `\cfrac`) under or enclosing the cursor.
- **Clear table cell & Insert empty table row below:** Empties the current cell inside a LaTeX table while keeping `&` separators and `\\` intact, and inserts a new empty row matching the table's column count directly below the current row.
- **Normalize BibTeX months & Cycle list environment:** Normalizes BibTeX `month` fields (`{January}`, `"Sept."`, `{03}`, etc.) to standard unbraced three-letter macros (`jan`..`dec`), and cycles the enclosing list environment between `itemize`, `enumerate`, and `description`.

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.10.2]

This release adds LaTeX math spacing cycling (`\,` → `\:` → `\;` → `\quad` → `\qquad` → `\!`), Greek letter case/variant toggling (`\delta` ↔ `\Delta`, `\phi` → `\Phi` → `\varphi`), table header row `\textbf` toggling, `\midrule`/`\hline` insertion below the current table row, copying all unique `\label` keys, and `\centering` toggling inside floats in the Command Palette across Windows, macOS, and Linux.

- **Cycle math spacing & Toggle Greek letter variants:** Inserts `\,` or cycles math spacing commands (`\,`, `\:`, `\;`, `\quad`, `\qquad`, `\!`, adding a space before following letters when needed), and toggles Greek letter macros between lowercase, uppercase, and `var` variants (`\delta` ↔ `\Delta`, `\phi` → `\Phi` → `\varphi`, `\epsilon` ↔ `\varepsilon`, etc.).
- **Toggle table header `\textbf` & Insert `\midrule`/`\hline` below:** Toggles `\textbf{…}` across all non-empty cells of the first data row in the enclosing LaTeX table, and inserts `\midrule` (or `\hline` for classic tables) directly below the current row matching its indentation.
- **Copy unique `\label` keys & Toggle float `\centering`:** Copies all unique sorted `\label{…}` keys in the file (skipping `%` comments) to the clipboard, and toggles `\centering` inside the enclosing `figure` or `table` float environment.

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.10.1]

This release adds set and logic operator cycling (`\in` → `\notin` → `\subset`…, `\forall` → `\exists`…), `\sqrt` wrapping/cycling, moving LaTeX table rows up and down, theorem-like environment cycling (`theorem` → `lemma` → `proposition` → `corollary`…), and copying all unique citation keys in the Command Palette across Windows, macOS, and Linux.

- **Cycle set/logic operators & Toggle `\sqrt`:** Cycles set operators (`\in`, `\notin`, `\subset`, `\subseteq`, `\supset`, `\supseteq`, `\cup`, `\cap`, `\setminus`) and logic operators (`\forall`, `\exists`, `\neg`, `\land`, `\lor`, `\implies`, `\iff`), and wraps selections or cycles `\sqrt{…}` → `\sqrt[n]{…}` → unwrapped.
- **Move LaTeX table row up / down:** Swaps the current data row with the row above or below inside the enclosing LaTeX table, stopping cleanly at horizontal rule boundaries (`\toprule`, `\midrule`, `\hline`, `\bottomrule`) and preserving the cursor column.
- **Cycle theorem environment & Copy unique citation keys:** Wraps selections in `\begin{theorem}` or cycles enclosing theorem-like environments (`theorem`, `lemma`, `proposition`, `corollary`, `definition`, `remark`, `example`, `proof`, preserving `*`), and copies all unique sorted citation keys referenced in the file (or all BibTeX entry keys in `.bib` files).

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.10.0]

This release adds LaTeX dots cycling (`...` → `\dots` → `\cdots` → `\ldots` → `\vdots` → `\ddots`), display math delimiter toggling (`\[…\]` ↔ `$$…$$`), moving LaTeX table columns left and right, `\begin{cases}` piecewise block insertion/wrapping, and multi-line LaTeX list item sorting in the Command Palette across Windows, macOS, and Linux.

- **Cycle LaTeX dots & Toggle display math delimiters:** Upgrades plain `...` to `\dots` and cycles through `\dots` → `\cdots` → `\ldots` → `\vdots` → `\ddots`, and toggles enclosing display math delimiters cleanly between `\[…\]` and `$$…$$`.
- **Move LaTeX table column left / right:** Swaps the current column with its left or right neighbor across all data rows of the enclosing LaTeX table while keeping the `tabular` column specification in sync.
- **Insert `\begin{cases}` block & Sort LaTeX list items:** Inserts a two-branch piecewise `cases` template or wraps selected lines into `\begin{cases} … \end{cases}`, and sorts multi-line `\item` blocks inside the enclosing `itemize`, `enumerate`, or `description` list (toggling ascending/descending on repeat).

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.9.9]

This release adds math accent cycling (`\hat` → `\tilde` → `\bar` → `\vec`…), big math operator cycling (`\sum` → `\prod` → `\int`…), Copy LaTeX table as Markdown, table column alignment cycling (`l` → `c` → `r`), figure/table float placement cycling (`[htbp]` → `[t]` → `[b]` → `[p]` → `[H]`), duplicate `\usepackage` removal, and BibTeX acronym protection & page-range normalization in the Command Palette across Windows, macOS, and Linux.

- **Cycle math accents & Big math operators:** Wraps selections or cycles enclosing math accents (`\hat`, `\tilde`, `\bar`, `\vec`, `\dot`, `\ddot`, `\overline`, `\widehat`, `\widetilde`), and inserts `\sum_{i=1}^{n}` or cycles big operators (`\sum`, `\prod`, `\int`, `\iint`, `\oint`, `\bigcup`, `\bigcap`, `\bigoplus`, `\bigotimes`).
- **Copy LaTeX table as Markdown & Cycle column alignment:** Exports the enclosing LaTeX table to the clipboard as a GitHub-Flavored Markdown table preserving `l`/`c`/`r` alignments, and cycles the current column's alignment (`l` → `c` → `r`) directly in the `tabular` column specification.
- **Cycle float placement & Deduplicate preamble `\usepackage` lines:** Cycles placement options (`[htbp]` → `[t]` → `[b]` → `[p]` → `[H]`) on the enclosing `figure`/`table` environment, and removes duplicate `\usepackage` declarations from the preamble while keeping the first occurrence.
- **Protect BibTeX title acronyms & Normalize page ranges:** Wraps unprotected uppercase acronyms and CamelCase terms (`{LLM}`, `{PyTorch}`, `{LaTeX}`) in BibTeX `title`/`booktitle` fields, and normalizes `pages` ranges (`10-20` or en-dash) to BibTeX double-hyphen (`10--20`).

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.9.8]

This release adds math relation/arrow upgrading and cycling (`<=` → `\le` → `\ge`, `->` → `\to` → `\Rightarrow`), inline math `\displaystyle` toggling, BibTeX noisy-field stripping and DOI normalization, `\item` prefix toggling on selected lines, and Markdown outline copying in the Command Palette across Windows, macOS, and Linux.

- **Cycle math relation/arrow & Toggle `\displaystyle`:** Upgrades ASCII operators (`<=`, `>=`, `!=`, `->`, `=>`, `<->`, `<=>`) and cycles LaTeX relations (`\le` → `\ge` → `\ne` → `\approx` → `\equiv` → `\sim`) and arrows (`\to` → `\Rightarrow` → `\leftrightarrow` → `\Leftrightarrow` → `\mapsto`), and toggles `\displaystyle` inside enclosing inline `$…$` or `\(…\)` math.
- **Strip noisy BibTeX fields & Normalize BibTeX DOIs:** Removes `abstract`, `file`, `keywords`, `mendeley-*`, `bdsk-*`, `urldate`, `annote`, `issn`, `isbn`, `date-added`, and `date-modified` fields from `.bib` entries, and strips `https://doi.org/` or `doi:` prefixes from `doi` fields with a summary toast.
- **Toggle `\item` prefix & Copy document outline as Markdown:** Toggles a leading `\item ` prefix on every non-empty selected line (preserving indentation), and copies all non-commented LaTeX sectioning headings (`\part` through `\subparagraph`, skipping verbatim blocks) as a nested Markdown bullet list.

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.9.7]

This release adds math font style cycling (`\mathbf` → `\mathcal` → `\mathbb` → `\mathfrak`…), math multiplication conversion (`*` → `\cdot` ↔ `\times`), Copy LaTeX table as CSV, `\hline` → `booktabs` table upgrading, URL linkification (`\url` ↔ `\href`), and text style cycling in the Command Palette across Windows, macOS, and Linux.

- **Cycle math font & Multiplication operator converter:** Wraps selections or cycles enclosing math font commands (`\mathbf`, `\mathcal`, `\mathbb`, `\mathfrak`, `\mathsf`, `\mathtt`, `\boldsymbol`), and converts bare `*` multiplication operators to `\cdot` (or toggles `\cdot` ↔ `\times`) while preserving starred environments and `^*` conjugates.
- **Copy LaTeX table as CSV & Upgrade `\hline` to `booktabs`:** Exports all data rows of the enclosing LaTeX table to the clipboard as RFC 4180 CSV with a row-count toast, and upgrades classic `\hline` + vertical-bar (`|l|c|r|`) tables to clean `booktabs` (`\toprule`, `\midrule`, `\bottomrule`).
- **Linkify URL (`\url` ↔ `\href`) & Cycle text style:** Wraps plain `http(s)://` URLs under the cursor in `\url{…}` and toggles `\url{…}` ↔ `\href{…}{link}`, and wraps or cycles text style commands (`\emph` → `\textbf` → `\textit` → `\texttt` → `\underline` → `\textsc`).

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.9.6]

This release adds math text command cycling (`\text` → `\mathrm` → `\operatorname`), auto-slashing of bare math functions, LaTeX table sorting by active column, line reversal, non-breaking spaces before `\ref`/`\cite`, and typographic dash conversion in the Command Palette across Windows, macOS, and Linux.

- **Wrap/cycle math text & Auto-slash math functions:** Wraps selections in `\text{…}` or cycles `\text` → `\mathrm` → `\operatorname`, and adds missing backslashes to standard LaTeX math functions (`sin` → `\sin`, `log` → `\log`, `lim` → `\lim`, etc.) in the selection or enclosing math block while preserving `\text`/`\mathrm`/`\begin`/`\end`/`\label`.
- **Sort LaTeX table by column & Reverse selected lines:** Sorts data rows of the enclosing LaTeX table by the column under the cursor (numerically when all cells are numeric, naturally alphabetically otherwise, preserving `\midrule`/`\hline` headers and toggling ascending/descending on repeat), and reverses the order of selected lines.
- **Insert non-breaking spaces (`~`) & Typographic dashes (`--`/`---`):** Replaces spaces before `\ref`/`\cite` commands with `~` and converts prose hyphens (` - ` → ` --- ` and numeric ranges `10-20` → `10--20`), skipping math, command arguments, `%` comments, and `verbatim`/`lstlisting`/`minted` environments.

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.9.5]

This release adds one-sentence-per-line paragraph formatting, whitespace normalization, `\cite` and `\ref` command variant cycling, math subscript/superscript swapping, and quick `\footnote{…}` insertion in the Command Palette across Windows, macOS, and Linux.

- **One sentence per line & Normalize whitespace:** Formats prose paragraphs with one sentence per line for clean Git diffs (respecting inline math, `{…}` arguments, and common abbreviations like `e.g.`, `i.e.`, `et al.`, `Fig.`), and normalizes indentation tabs, trailing whitespace, and repeated spaces outside aligned tables.
- **Cycle `\cite` & `\ref` variants:** Cycles the citation command under the cursor through `\cite` → `\citep` → `\citet` → `\parencite` → `\textcite` → `\autocite` and the cross-reference command through `\ref` → `\eqref` → `\cref` → `\Cref` → `\autoref` → `\pageref`, preserving optional arguments and keys.
- **Swap math subscript/superscript & Insert `\footnote{…}`:** Swaps adjacent `_a^b` ↔ `^b_a` math scripts (including braced groups and control sequences like `\sum_{i=1}^{\infty}`), and wraps the active selection in `\footnote{…}` or inserts `\footnote{}` with the cursor inside the braces.

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.9.4]

This release adds matrix environment cycling, `$…$` ↔ `\(…\)` inline math delimiter toggling, bidirectional Unicode ↔ LaTeX accent macro conversion, and quick next/previous section heading navigation in the Command Palette across Windows, macOS, and Linux.

- **Cycle matrix environment & Toggle inline math delimiters:** Cycles enclosing LaTeX matrix environments through `pmatrix` → `bmatrix` → `Bmatrix` → `vmatrix` → `Vmatrix` → `matrix` (preserving `*` variants from `mathtools`), and toggles inline math delimiters between `$…$` and `\(…\)` at the cursor or across the active selection.
- **Unicode ↔ LaTeX accent converters:** Converts accented Unicode characters and typographic punctuation (`é`, `ñ`, `ü`, `ç`, `ß`, `¡`, `¿`, `—`, `–`, `…`, etc.) to portable ASCII LaTeX macros (`\'{e}`, `\~{n}`, `\"{u}`, `\c{c}`, `---`, `\ldots{}`) and back across the selection or full document.
- **Jump to next / previous section heading:** Navigates forward and backward across `\part`, `\chapter`, `\section`, `\subsection`, `\subsubsection`, `\paragraph`, and `\subparagraph` headings with wrap-around, comment skipping, and a progress toast.

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.9.3]

This release adds slash-to-`\frac` math conversion, LaTeX-aware UPPERCASE/lowercase transforms, line deduplication & blank-line collapsing, and innermost LaTeX command unwrapping in the Command Palette across Windows, macOS, and Linux.

- **Convert `a/b` to `\frac{a}{b}` & LaTeX-aware case transforms:** Converts selected `num/den` expressions (or the fraction under the cursor, stripping redundant outer parentheses like `(a + b)/(c + d)`) into `\frac{num}{den}`, and transforms selected text to UPPERCASE or lowercase while keeping LaTeX commands (`\LaTeX`, `\emph`, etc.) intact.
- **Remove duplicate lines & Collapse consecutive blank lines:** Deduplicates selected lines preserving order of first occurrence, and collapses runs of two or more consecutive blank or whitespace-only lines into a single blank line across the selection or full document.
- **Unwrap enclosing LaTeX command:** Strips the innermost LaTeX command wrapping the cursor (e.g. `\textbf{foo}` → `foo`, `\textcolor{red}{text}` → `text`), handling nested braces and optional arguments while skipping structural commands like `\begin`, `\end`, `\documentclass`, and `\usepackage`.

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.9.2]

This release adds citation key sorting & BibTeX deduplication, Join lines & Duplicate line/selection, and dated `% TODO` comments with TODO/FIXME navigation in the Command Palette across Windows, macOS, and Linux.

- **Sort keys in `\cite{…}` & Remove duplicate BibTeX entries:** Sorts and deduplicates comma-separated citation keys across `\cite`, `\citep`, `\citet`, `\parencite`, `\textcite`, `\autocite`, etc. (preserving optional notes), and removes duplicate BibTeX entries sharing the same key while keeping the richer entry.
- **Join lines & Duplicate line or selection:** Joins selected lines (or current + next line) while cleanly stripping leading indentation and duplicate `%` comment prefixes, and duplicates the current line below or the active selection inline.
- **Insert dated `% TODO` & Jump to next TODO / FIXME:** Inserts `% TODO(YYYY-MM-DD): ` at the cursor (wrapping any selected text) and cycles through `% TODO`, `% FIXME`, `% XXX`, `% HACK`, and `\todo{…}` markers with wrap-around and a progress toast.

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.9.1]

This release adds LaTeX table row duplication & transposition, display math environment cycling, LaTeX special character escaping, and load-order-aware `\usepackage` sorting to the Command Palette across Windows, macOS, and Linux.

- **Duplicate table row & Transpose LaTeX table:** Duplicates the active table row directly below it, or transposes rows and columns of the enclosing `tabular`/`tabularx`/`longtable`/`array`/matrix environment while updating the column spec and preserving `booktabs` rules.
- **Cycle math environment:** Cycles enclosing display math environments through `equation` → `align` → `gather` → `multline` → `equation` (preserving `*`), and upgrades `\[…\]` blocks to `\begin{equation}…\end{equation}`.
- **Escape LaTeX specials & Sort `\usepackage` in preamble:** Escapes unescaped `%`, `&`, `_`, `#`, `$`, `~`, `^` in the selection without double-escaping, and sorts contiguous `\usepackage` blocks alphabetically while keeping `hyperref` and `cleveref` at the end.

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.9.0]

This milestone release adds CSV/TSV-to-LaTeX table conversion, Extract selection to `\input{…}` file refactoring, and atomic `\label{…}` + reference renaming across Windows, macOS, and Linux.

- **Convert CSV / TSV selection to LaTeX table:** Parses comma-, semicolon-, or tab-delimited rows (including quoted CSV fields), escapes LaTeX specials outside math, automatically infers right alignment (`r`) for numeric columns, and emits a column-aligned `booktabs` `tabular`.
- **Extract selection to `\input{…}` file:** Suggests a slugified relative `.tex` filename from the first section heading in the selection, writes the extracted content to disk, replaces the selection with `\input{…}`, and refreshes the project tree.
- **Rename `\label{…}` and all references:** Detects the label key under the cursor inside `\label`, `\ref`, `\eqref`, `\cref`/`\Cref` (including multi-key lists), `\autoref`, `\pageref`, `\nameref`, or `\vref`, and renames every non-commented occurrence atomically with a confirmation toast.

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.8.9]

This release adds paragraph reflow (80 columns), LaTeX comment stripping, LaTeX table column insertion & deletion, and math delimiter size cycling to the Command Palette across Windows, macOS, and Linux.

- **Reflow paragraph (80 columns) & Strip LaTeX comments (`%`):** Hard-wraps prose paragraphs to 80 columns without breaking inline math (`$…$`) or brace arguments (`\cite{…}`), and strips `%` comments cleanly before submission while preserving escaped `\%` and `verbatim`/`lstlisting`/`minted` blocks.
- **Insert & Delete LaTeX table columns:** Inserts a column after the cursor or deletes the column under the cursor across `tabular`, `tabular*`, `tabularx`, `tabulary`, `longtable`, `array`, and matrix environments — updating both the column specification and every data row while skipping rules and `\multicolumn` rows.
- **Cycle LaTeX delimiter size:** Cycles the innermost matched delimiter pair under the cursor (`(…)`, `[…]`, `\{…\}`, `\langle…\rangle`, `\lvert…\rvert`, `\lfloor…\rfloor`, `\lceil…\rceil`) through plain → `\left`/`\right` → `\bigl`/`\bigr` → `\Bigl`/`\Bigr` → `\biggl`/`\biggr` → `\Biggl`/`\Biggr` → plain.

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.8.8]

This release adds LaTeX section level promote/demote & list conversion commands, a Markdown-to-LaTeX converter, and a Copy as plain text (strip LaTeX) command in the Command Palette across Windows, macOS, and Linux.

- **Promote / Demote LaTeX section level & Convert to list:** Shifts sectioning commands (`\part` ↔ `\chapter` ↔ `\section` ↔ `\subsection` ↔ `\subsubsection` ↔ `\paragraph` ↔ `\subparagraph`) on the current line or across selections while preserving `*` and optional `[short]` titles; converts lines into `\begin{itemize}`/`\begin{enumerate}` lists or toggles between `itemize` and `enumerate` when inside a list.
- **Convert Markdown to LaTeX:** Converts Markdown headings (`#`–`####`), fenced code blocks (`verbatim`), unordered/ordered lists, `**bold**`, `*italic*`, `` `code` ``, and `[links](url)` into LaTeX while leaving math spans untouched.
- **Copy as plain text (strip LaTeX):** Strips preamble, comments, citations, labels, and LaTeX markup from the selection or document into clean paragraph-preserving plain text, copies it to the clipboard, and shows a word-count toast.

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.8.7]

This release adds BibTeX formatting & sorting, a smart `\label{prefix:slug}` generator, an Unwrap LaTeX environment command, and a clickable status bar Go to Line indicator across Windows, macOS, and Linux.

- **Format and sort BibTeX entries:** Formats `.bib` entries with aligned `field = {value}` columns, sorts entries alphabetically by citation key, and preserves `@string` and `@preamble` blocks at the top.
- **Insert smart `\label{prefix:slug}`:** Generates clean ASCII slugs with semantic prefixes (`sec:`, `subsec:`, `fig:`, `tab:`, `eq:`, `thm:`, `lst:`, etc.) from the nearest section heading, `\caption{…}`, or enclosing LaTeX environment.
- **Unwrap enclosing LaTeX environment & clickable status bar Go to Line:** Removes the enclosing `\begin{env}…\end{env}` wrapper and outdents its inner body (safely skipping `document`), and turns the bottom status bar `Ln X, Col Y` indicator into a clickable button that opens the Go to Line modal (`Ctrl/Cmd+G`).

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.8.6]

This release adds progressive environment selection, LaTeX quote & Title Case converters, and one-click LaTeX table column alignment (`&`) to the editor Command Palette across Windows, macOS, and Linux.

- **Select enclosing LaTeX environment:** Selects the inner body of the enclosing `\begin{env}…\end{env}` block on first run, and expands to include `\begin` and `\end` on repeat invocation.
- **Convert quotes to LaTeX & Title Case:** Converts straight/curly double quotes into typographic LaTeX `` ``…'' `` quotes (preserving escaped `\"` umlauts), and transforms selections to Title Case while leaving LaTeX commands (`\LaTeX`, `\emph`, etc.) untouched.
- **Align LaTeX table columns (`&`):** Aligns `&` column separators neatly across `tabular`, `align`, and matrix environments (or any selected rows) while preserving `booktabs` rules (`\toprule`/`\midrule`/`\bottomrule`) and indentation.

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.8.5]

This release adds three LaTeX authoring power commands — Toggle Starred Environment/Section (`*`), Switch Inline/Display Math (`$` ↔ `\[…\]`), and Jump to Matching `\begin`/`\end` (`Ctrl/Cmd+M`) — across Windows, macOS, and Linux.

- **Toggle starred environment / section (`*`):** Switch numbered and unnumbered LaTeX sectioning commands (`\section` ↔ `\section*`, `\subsection` ↔ `\subsection*`) or innermost enclosing `\begin{env}…\end{env}` pairs (`equation` ↔ `equation*`, `align` ↔ `align*`, etc.) atomically from the Command Palette.
- **Switch inline ↔ display math (`$` ↔ `\[…\]`):** Convert inline math (`$…$`, `\(…\)`) into indented display math (`\[…\]`) and back in one action from the Command Palette.
- **Jump to matching `\begin` / `\end` (`Ctrl/Cmd+M`):** Jump directly between the opening `\begin{env}` and closing `\end{env}` of the enclosing LaTeX environment (respecting nested blocks).

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.8.4]

This release adds a Wrap in LaTeX Environment modal (`Ctrl/Cmd+Shift+E`), smooth `Ctrl/Cmd+Wheel` PDF zooming with expanded PDF Command Palette actions, and live duplicate `\label` warnings across Windows, macOS, and Linux.

- **Wrap in LaTeX environment (`Ctrl/Cmd+Shift+E`):** Filterable modal over 25 common LaTeX environments (plus any custom name) that wraps and auto-indents the current selection — or inserts an empty `\begin{…}…\end{…}` block with the cursor inside.
- **PDF `Ctrl/Cmd+Wheel` zoom & Command Palette actions:** Smoothly zoom the PDF preview with `Ctrl/Cmd+Wheel`, and run **Zoom in**, **Zoom out**, **Rotate 90°**, **Two-page spread**, and **Find in PDF** directly from the Command Palette.
- **Live duplicate `\label` warnings:** Detects duplicate `\label{…}` definitions across the entire project index and underlines them live with a localized warning tooltip.

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.8.3]

This release adds an editor tab context menu with middle-click close, new text utility commands in the Command Palette, and live inline warnings for unresolved LaTeX labels and citations across Windows, macOS, and Linux.

- **Editor tab context menu & middle-click close:** Right-click any editor tab to **Close**, **Close others**, **Close all**, or **Copy relative path**, or middle-click a tab to close it immediately.
- **Text utility commands in Command Palette:** Added **Sort selected lines** (natural case-insensitive sort), **Trim trailing whitespace**, and **Insert today's date (`YYYY-MM-DD`)**.
- **Live unresolved `\ref` and `\cite` warnings:** Undefined `\ref`/`\eqref`/`\cref` labels and missing `\cite`/`\parencite` keys are underlined live with a subtle dashed warning indicator and localized hover message backed by the project index.

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.8.2]

This release adds live `\ref`/`\input` hover previews with `Ctrl/Cmd+Click` navigation, a Go to Line modal (`Ctrl/Cmd+G`), curated LaTeX math symbol completions with Unicode previews, and Fold/Unfold All commands across Windows, macOS, and Linux.

- **Label & include hover preview + `Ctrl/Cmd+Click` Go-to-Definition:** Hover over any `\ref`, `\eqref`, `\pageref`, `\autoref`, `\nameref`, `\cref`, or `\input`/`\include` target to inspect its destination `file:line` and jump with a click — or `Ctrl/Cmd+Click` straight from the editor.
- **Go to Line (`Ctrl/Cmd+G`):** Keyboard-driven modal showing current and total lines with instant jump on `Enter`, also available in the Command Palette.
- **Math symbol completions & Fold/Unfold All:** Added 85+ curated Greek letters, operators, relations, and math typography commands with inline Unicode glyph previews (`\alpha` → `α`, `\infty` → `∞`, `\sum` → `∑`, etc.), plus **Fold all sections** and **Unfold all sections** in the Command Palette.

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.8.1]

This release adds 2-space `Tab` / `Shift+Tab` editor indentation, live BibTeX citation hover tooltips, PDF fit/dim Command Palette actions, and a split KaTeX bundle across Windows, macOS, and Linux.

- **2-space `Tab` / `Shift+Tab` indentation:** Indent and unindent lines or selections with `Tab` and `Shift+Tab` using clean 2-space LaTeX indentation.
- **Live BibTeX citation hover tooltips:** Hover over any citation key inside `\cite`, `\parencite`, `\textcite`, `\autocite`, `\citep`, `\citet`, and related BibLaTeX/natbib commands to inspect the entry's title, authors, year, and `.bib` key inline.
- **PDF fit/dim Command Palette commands & KaTeX code splitting:** Added **Fit width**, **Fit page**, and **Dim page** actions to the Command Palette, and split KaTeX into its own production chunk to keep the main app bundle lean.

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.8.0]

This release adds Quick Section Jump (`Ctrl/Cmd+Shift+O`), smart LaTeX environment & package autocompletions, and expanded Command Palette actions across Windows, macOS, and Linux.

- **Quick Section Jump (`Ctrl/Cmd+Shift+O`):** Searchable modal over the project's full LaTeX outline with hierarchical indentation and `file:line` locations — filter by section title or filename and jump on `Enter`.
- **LaTeX environment & package completions:** Curated autocompletion inside `\begin{…}` / `\end{…}` (41 common environments including `align*`, `figure`, `table`, `frame`, `tikzpicture`, `lstlisting`) and `\usepackage{…}` / `\RequirePackage{…}` (35 common packages, supporting comma-separated lists).
- **Command Palette export & clean actions:** Added **Recompile from scratch**, **Download PDF**, and **Export project as ZIP** directly to the editor Command Palette, and updated the README keyboard shortcuts table.

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.7.4]

This release adds a fuzzy Quick File Switcher (`Ctrl/Cmd+P`), matching bracket & active line highlighting, and keyboard error jumping (`F8` / `Shift+F8`) across Windows, macOS, and Linux.

- **Quick File Switcher (`Ctrl/Cmd+P`):** Fuzzy file switcher across every file in the open project (prioritizing `.tex`/`.bib` sources) with arrow-key navigation and instant opening, also available from the Command Palette.
- **Bracket matching & active line highlight:** CodeMirror `bracketMatching()` with crisp accent/error pair outlines plus subtle active-line tinting tuned for both Catppuccin Latte and Mocha.
- **Next / Previous Compiler Error (`F8` / `Shift+F8`):** Cycle straight through compiler errors (or warnings when no errors are present) and jump to the exact file and line without touching the mouse.

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.7.3]

This release adds editor font-size zoom controls, 90° PDF page rotation, and a distraction-free Focus Mode across Windows, macOS, and Linux.

- **Editor font size zoom (`Ctrl/Cmd+=`, `Ctrl/Cmd+-`, `Ctrl/Cmd+0`):** Adjust the LaTeX editor font size between `11px` and `24px` via keyboard shortcuts or compact `- / 14px / +` controls in the status bar, persisted per project.
- **90° PDF page rotation:** Rotate pages cleanly (`0°`/`90°`/`180°`/`270°`) from the PDF viewer toolbar for inspecting landscape tables, posters, and figures while keeping SyncTeX coordinates aligned.
- **Distraction-free Focus Mode (`Ctrl/Cmd+\`):** Collapse the sidebar and activity rail in one click (header button, Command Palette, or `Ctrl/Cmd+\`) so the editor and PDF preview fill 100% of the window width.

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.7.2]

This release adds one-click PDF export from the preview toolbar, live KaTeX math hover tooltips in Source mode, and a per-project word-wrap toggle in the editor status bar.

- **One-click Export PDF in PDF viewer:** Download button right in the PDF preview toolbar to save the compiled PDF anywhere on disk via the native Save dialog.
- **Live KaTeX math hover preview:** Hover over any inline (`$…$`, `\(…\)`) or display (`$$…$$`, `\[…\]`, `equation`/`align`/`gather`) LaTeX math expression in Source mode to see a crisp floating KaTeX preview tooltip without switching modes.
- **Persisted editor word-wrap toggle:** Click **Wrap: On / Off** in the editor bottom status bar to toggle soft line wrapping on the fly, persisted per project in layout state.

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.7.1]

This release adds daily LaTeX writing ergonomics to the editor across Windows, macOS, and Linux.

- **Editor status bar & live LaTeX-aware word count:** Sleek bottom status bar showing live cursor line/column (`Ln X, Col Y`), selection length, and prose word/character counts (ignoring preamble, `%` comments, citations/refs, and raw command names while counting Unicode words and math expressions separately in the tooltip).
- **Smart `\item` list continuation on `Enter`:** Pressing `Enter` on a non-empty `\item` line automatically inserts an indented `\item ` on the next line; pressing `Enter` on an empty `\item ` clears the marker to exit the list cleanly.
- **Drag-and-drop images & PDFs onto the editor:** Drag PNG, JPEG, WebP, or PDF figures from your file manager onto a `.tex` buffer (with a drop-zone overlay) to sanitize and save them under `figures/`, auto-add `\usepackage{graphicx}`, and insert a `\begin{figure}` block at the drop position.

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.7.0]

This release introduces a brand-new Tinteiro logo and desktop UX polish pass alongside clipboard image pasting, DOI → BibTeX import, and two-page spread mode in the PDF reader.

- **New Tinteiro logo & desktop icons:** Cobalt-blue and silver fountain-pen nib + ink droplet icon across Windows (`.ico`), macOS (`.icns`), Linux PNGs, in-app headers (`BrandMark`), and the documentation portal.
- **Desktop UX & visual design polish:** Refined design tokens (semantic elevations, radii, easing, subtle hover surfaces), slim theme-blended scrollbars, elevated dialogs with backdrop blur and smooth entrance animation, polished segmented Source/Visual toggle, table row hovers, and deeper PDF paper shadows — all preserving WCAG AA contrast in both Catppuccin Latte and Mocha.
- **Clipboard image paste into `.tex`:** Press `Ctrl/Cmd+V` with a PNG, JPEG, or WebP image on the clipboard to save it into `figures/` with collision-free naming, auto-add `\usepackage{graphicx}`, and insert a complete `\begin{figure}…\includegraphics` snippet.
- **DOI → BibTeX quick import:** Paste any DOI (e.g. `10.1145/...` or `https://doi.org/...`) in the Reference Library to fetch and import its formatted BibTeX entry via `doi.org` content negotiation.
- **Two-page spread mode in PDF viewer:** Toggle side-by-side book/paper spread layout directly from the PDF toolbar.
- **Overhauled `README.md`:** Modern showcase README with logo, release/CI/license badges, full feature highlights, cross-platform download instructions, shortcuts, and `tinteiro-sync` self-hosting guide.

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.6.2]

This release adds project file upload, a categorized searchable LaTeX symbol picker, and an on-demand zero-telemetry update checker across Windows, macOS, and Linux.

- **Upload files to project:** Toolbar button and context menu action (**Upload files…**) in the file tree to copy images, `.tex`, `.bib`, and assets from disk into the project root or any subfolder with automatic `name-1.ext` collision disambiguation and no overwrites.
- **Categorized searchable LaTeX symbol picker:** Visual picker with 76 LaTeX math symbols organized into Greek, Operators, Relations, Arrows, and Logic & Sets, with live filtering and automatic `$…$` wrapping outside math mode, accessible from **Insert → Symbol** and the `Ω` toolbar button.
- **On-demand zero-telemetry update checker:** **Check for updates** button in Preferences querying the latest GitHub Release only when requested and offering a direct download link when a newer version is available.

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.6.1]

This release adds Overleaf-style daily writing tools to the editor and PDF preview across Windows, macOS, and Linux.

- **Editor formatting toolbar & keyboard shortcuts:** Compact LaTeX formatting toolbar in the editor with Bold (`Ctrl/Cmd+B`), Italic (`Ctrl/Cmd+I`), Monospace (`Ctrl/Cmd+E`), Section/Subsection headings, inline and display math, bulleted/numbered lists, citation/reference insertion, and multi-line `%` comment toggle (`Ctrl/Cmd+/`), with automatic wrap/unwrap toggling.
- **Interactive visual LaTeX table builder:** Visual grid editor accessible from **Insert → Table** and the toolbar (`⊞`) with row/column steppers, per-column `l`/`c`/`r` alignment toggles, bold header row, `booktabs` mode (auto-adding `\usepackage{booktabs}`), caption/label fields, and live LaTeX preview.
- **PDF viewer text search:** Toggleable search bar in the PDF preview with per-compilation cached `pdf.js` text extraction, match counter, and `Enter` / `Shift+Enter` / `‹` / `›` navigation across pages.

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.6.0]

This release upgrades the pure-Rust FastTeX engine, registers native `tinteiro://` OS deep links, adds visual page previews to the templates gallery, and ships official installers for Windows, macOS, and Linux.

- **FastTeX Rust engine v2 (`tinteiro-fasttex`):** Adds true mixed-font inline paragraphs (`\textbf`, `\emph`, `\texttt`), inline superscripts/subscripts, stacked vector fractions (`\frac{a}{b}`), numbered `equation` environments, nested `itemize`/`enumerate` lists, crisp `booktabs`/`\hline` tables, native JPEG embedding (`DCTDecode`) for `\includegraphics`, BibTeX (`\bibliography` / `\thebibliography`) citation numbering and References generation, and Beamer `\begin{frame}` slides — all in pure Rust in milliseconds.
- **Native `tinteiro://` OS deep-link handler:** Registers the `tinteiro://` URL scheme across Windows, macOS, and Linux via `tauri-plugin-deep-link`. Clicking `tinteiro://join/...`, `tinteiro://vault/...`, or `tinteiro://template/<id>` links from a browser opens Tinteiro and pre-fills the Join, Cloud Vault, or New Project dialog automatically.
- **Visual page thumbnails in Templates Gallery:** Every built-in template card in both the desktop app and the web portal (`/templates/`) now displays a visual page preview (two-column paper, Beamer slide, poster, CV, thesis, letter, homework, article) with a **View LaTeX / View preview** toggle and one-click **Open in Tinteiro** buttons on the web.
- **Official cross-platform installers:** Releases now build and publish Windows (`.exe` / `.msi`), macOS Apple Silicon (`.dmg`), and Linux x64 (`.deb` / `.AppImage`) installers with a unified `SHA256SUMS.txt`.

The desktop installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.5.1]

This release focuses on compilation speed, multi-device sync, a dedicated LaTeX templates gallery, and security/reliability hardening across the entire codebase.

- **Faster incremental compilation & FastTeX Rust engine:** Reuses warm Tectonic intermediate workspaces (`.aux`/`.bbl`/`.toc`/`.out`) across builds and performs smart single-pass `--reruns 0 --only-cached` builds when only body prose changes (automatically falling back to a full pass when preamble or structure changes). Adds `tinteiro-fasttex`, a pure-Rust in-memory LaTeX-to-PDF engine (`pdf-writer`, <10 ms, zero subprocesses) selectable as **FastTeX (Rust, instant)** alongside Tectonic and `latexmk`.
- **Zero-account multi-device E2EE Cloud Vault:** Link multiple computers with a client-side secret **Vault link** (`#key` never leaves the device) to sync your project list and encrypted project rooms automatically via `tinteiro-sync` — no accounts, emails, or passwords.
- **LaTeX Templates Gallery:** Dedicated **Templates** gallery inside the desktop app and at `/templates/` on the web portal, with search, 6 illustrated category cards, 12 original MIT LaTeX templates (`blank`, `article`, `preprint`, `report`, `book`, `beamer`, `poster`, `cvpr`, `cv`, `letter`, `homework`, `thesis`), live source previews, one-click project creation, and local folder template import.
- **Full-repository audit & hardening (22 fixes):** Strict 64-hex hash validation, capped downloads/reads and WebSocket room quotas, `Authorization: Bearer` WS auth with token revocation, bounded compile output streaming, remote file deletion sync, safe symlink/recursion guards in project duplication and deletion, `KaTeX` `trust: false` + `maxExpand`, and UI/memory lifecycle cleanups.

The Windows installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.5.0]

Phase 5 brings end-to-end encrypted collaboration that works even when co-authors are offline, zero-credential per-project display-name cookies, institutional configuration, a source-preserving visual editor mode, and offline documentation Q&A.

- **Always-available E2EE collaboration:** New `tinteiro-sync` zero-knowledge store-and-forward server (`axum` + WebSocket + `Dockerfile`) paired with `yrs` multi-file CRDTs and `XChaCha20-Poly1305` encryption (encryption keys stay in the client-side `#fragment` of role-specific invite links). Share rooms, copy `Editor` / `Commenter` / `Viewer` links, join shared projects even when the host is offline, see live coloured remote cursors and selections in CodeMirror 6, filter by **Shared** in the workspace, and configure a default sync server URL in Preferences.
- **Zero-credential per-project cookies & institutional policy:** Entering a shared project for the first time prompts only for a display name stored locally per project in `project-identities.json` (no accounts, emails, or passwords), automatically attributing live cursors, margin comments, and LaTeX-escaped `\author{…}` template fields. Optional read-only `policy.json` preconfigures institutional sync server URLs, defaults, and extra template directories.
- **Source-preserving Visual Mode:** Instant **Source / Visual** toggle in the editor powered by `tinteiro-core::visual` and CodeMirror 6 decorations + `KaTeX` math rendering. Toggling mutates zero bytes of the `.tex` file, reveals raw LaTeX automatically when the cursor enters a construct, and leaves preambles, `%` comments, custom macros, and `verbatim` blocks untouched.
- **Offline documentation Q&A:** Build-time heading indexer and deterministic BM25 retrieval across English, Spanish, and Galician in both the desktop app (**Ask the guides** in Menu, Preferences, and Command Palette) and the web portal (`/ask`), citing exact sections verbatim and abstaining to support links when a topic is uncovered.
- **Compile status feedback:** Animated compiling spinner and status indicator in the top bar and PDF preview corner while a build is running.

The Windows installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

## [0.4.0]

Phase 4 completes the local workspace and reference library workflow, still 100% offline with no account or server required.

- **Workspace:** Archive view, tags with creation and filtering, search by title/path/tag, sorting by last modified or title, "Show more" pagination, multi-selection with bulk archive/tagging/export, origin badges (`Imported`), project duplication, and per-project context menus (including direct `.zip` and `.pdf` download).
- **Trash and restore:** Separate Projects and References tabs with counts and empty states, record restoration, explicit confirmation distinguishing removing a project record from deleting its external folder on disk, and a configurable 30-day retention policy.
- **Reference library:** Shared local BibTeX library accessible from both the workspace and the editor rail, with search by author/year/title/key, `.bib` import/export, automatic duplicate-key disambiguation, one-click `\cite{}` insertion copying entries into the project's `references.bib` (preserving project bibliographies if a library item is later removed), and export-based Zotero refresh.
- **Preferences and help:** Unified local Preferences dialog (theme, language, autosave, default LaTeX engine, trash retention, and localized documentation portal links) plus an expanded 7-template MIT catalogue with live previews and local folder template import.

The Windows installers are unsigned. The [user guide](https://pabloseijo.github.io/tinteiro/) covers installation, editing, compilation and troubleshooting.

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
