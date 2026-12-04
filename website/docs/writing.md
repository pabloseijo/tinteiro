---
title: "Writing in LaTeX"
---

## Why LaTeX?

Write the document as plain text with commands for its structure. A TeX engine applies the document class and produces a PDF. Commands such as `\section{Method}` and `\emph{important}` retain their meaning if you later change the layout.

## Figures, tables and symbols

Add `\usepackage{graphicx}` before `\begin{document}`. With an image at `figures/sample.png`, use `\includegraphics[width=.6\linewidth]{figures/sample.png}`. Give the figure a caption that explains what the reader should take from it.

For a small table try the example below. Inside a paragraph, type `$\alpha + \beta$` to produce Greek letters in math mode.

```latex
\begin{tabular}{lc}
\hline
Sample & Count \\
\hline
A & 12 \\
B & 18 \\
\hline
\end{tabular}
```

In development builds after 0.1.0, **Insert** in the editor toolbar of a LaTeX file writes these for you at the cursor:

- **Table** adds a `table` environment with a two-column `tabular`, a caption and a label.
- **Figure** lists the project's images and PDFs and adds a `figure` environment for the one you choose. If the file has a preamble without `graphicx`, it adds `\usepackage{graphicx}`.
- **Symbol** adds a command such as `\alpha` or `\leq`, inside `$…$` unless the cursor is already in math.

Selected text becomes the caption. Environments go on lines of their own, and the rest of the file stays as it was. Press **Tab** to move between the caption, the label and the table cells.

## Move around the source

- **Ctrl+F** finds and replaces in the open file, and **Ctrl+Alt+G** goes to a line.
- **Ctrl+Shift+[** folds the section or environment at the cursor, and **Ctrl+Shift+]** unfolds it.
- **Document outline** below the file tree opens a heading's file at its line; see [Projects](projects.md).
- Compiler errors are marked beside their line. Click an error in the log to open it; see [Compile](compile.md#compiler-errors).
- To go from the source to the PDF and back, see [PDF preview](pdf.md).

On macOS, use **⌘** instead of **Ctrl**; folding is **⌘⌥[** and **⌘⌥]**.

## Complete commands and project references

Development builds after 0.1.0 suggest LaTeX commands as you type. Use **Ctrl+Space** to open suggestions, the arrow keys to select an item and **Enter** to insert it. Inside `\ref{…}`, `\cref{…}`, `\eqref{…}` and `\label{…}`, suggestions come from project labels. `\cite{…}` offers keys from project `.bib` files, with the author and year beside each key and the title on the selected suggestion. `\includegraphics{…}` suggests images and PDFs. `\input{…}` and `\include{…}` suggest source paths.

## Find and replace across a project

Open **Find in project** in the sidebar or press **Ctrl+Shift+F** (**⌘+Shift+F** on macOS). The search uses saved editable text files. Select a result to open its file at the matching line. You can match case, require whole words or enable regular expressions.

Turn on **Replace**, enter the new text and select **Preview**. In regular expression mode, `$1` inserts the first captured group. For example, `Note (\d+)` with replacement `Remark $1` changes `Note 12` to `Remark 12`. Review the changes, then select **Replace all**. Save pending edits in affected files first. If a file changed on disk after the preview, run the search again.

**Undo last replacement** restores the whole batch while the project stays open. It stops before writing if a file in the batch has changed since the replacement.

## Spell checking

In a LaTeX file, open **Spelling** in the editor toolbar and choose English, Spanish or Galician. The installers include the three dictionaries, which work offline. To use another dictionary for a language, choose **Import dictionary** and select a UTF-8 Hunspell `.aff` file with its matching `.dic` file in the same folder; it replaces the included one. Your language choice is saved per project.

Move over an underlined word to see suggested replacements or add it to `.tinteiro/dictionary.txt`. This word list belongs to the project. The checker skips LaTeX commands, math, citation keys, labels, comments and verbatim text.

The included dictionaries are [SCOWL English](https://github.com/LibreOffice/dictionaries/blob/79195b017e6d70151337856c59e7d13d311d6630/en/README_en_US.txt), [RLA-ES Spanish](https://github.com/LibreOffice/dictionaries/blob/79195b017e6d70151337856c59e7d13d311d6630/es/LICENSE.md) and [Proxecto Trasno Galician](https://github.com/LibreOffice/dictionaries/blob/79195b017e6d70151337856c59e7d13d311d6630/gl/README).
