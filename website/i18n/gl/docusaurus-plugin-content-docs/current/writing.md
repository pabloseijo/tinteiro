---
title: "Escribir en LaTeX"
---

## Por que LaTeX?

Escribe o documento en texto plano con ordes que describan a súa estrutura. Un motor TeX aplica a clase do documento e xera un PDF. Ordes como `\section{Método}` e `\emph{importante}` conservan o significado se cambias a maquetación.

## Figuras, táboas e símbolos

Engade `\usepackage{graphicx}` antes de `\begin{document}`. Se a imaxe está en `figures/sample.png`, usa `\includegraphics[width=.6\linewidth]{figures/sample.png}`. Engade un pé que explique que debe extraer o lector da figura.

Para unha táboa sinxela, proba o exemplo de abaixo. Nun parágrafo, escribe `$\alpha + \beta$` para obter letras gregas en modo matemático.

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
