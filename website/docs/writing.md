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

## Complete commands and project references

Development builds after 0.1.0 suggest LaTeX commands as you type. Use **Ctrl+Space** to open suggestions, the arrow keys to select an item and **Enter** to insert it. Inside `\ref{…}`, `\cref{…}`, `\eqref{…}` and `\label{…}`, suggestions come from project labels. `\cite{…}` offers keys from project `.bib` files, with the author and year beside each key and the title on the selected suggestion. `\includegraphics{…}` suggests images and PDFs. `\input{…}` and `\include{…}` suggest source paths.

## Find and replace across a project

Open **Find in project** in the sidebar or press **Ctrl+Shift+F** (**⌘+Shift+F** on macOS). The search uses saved editable text files. Select a result to open its file at the matching line. You can match case, require whole words or enable regular expressions.

Turn on **Replace**, enter the new text and select **Preview**. In regular expression mode, `$1` inserts the first captured group. For example, `Note (\d+)` with replacement `Remark $1` changes `Note 12` to `Remark 12`. Review the changes, then select **Replace all**. Save pending edits in affected files first. If a file changed on disk after the preview, run the search again.

**Undo last replacement** restores the whole batch while the project stays open. It stops before writing if a file in the batch has changed since the replacement.
