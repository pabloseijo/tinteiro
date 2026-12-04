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
