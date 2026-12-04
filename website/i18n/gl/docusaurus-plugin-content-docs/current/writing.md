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

## Completar ordes e referencias do proxecto

As compilacións de desenvolvemento posteriores á 0.1.0 suxiren ordes LaTeX ao escribir. Preme **Ctrl+Espazo** para abrir as suxestións, usa as frechas para escoller unha e **Intro** para inserila. Dentro de `\ref{…}`, `\cref{…}`, `\eqref{…}` e `\label{…}` suxírense etiquetas do proxecto. `\cite{…}` ofrece chaves dos ficheiros `.bib`, co autor e o ano xunto a cada chave e o título na suxestión escollida. `\includegraphics{…}` suxire imaxes e PDF. `\input{…}` e `\include{…}` suxiren rutas de ficheiros fonte.
