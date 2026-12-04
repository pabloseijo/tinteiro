---
title: "Escribir en LaTeX"
---

## ¿Por qué LaTeX?

Escribe el documento en texto plano con órdenes que describen su estructura. Un motor TeX aplica la clase del documento y genera un PDF. Órdenes como `\section{Método}` y `\emph{importante}` conservan su significado si cambias la maquetación.

## Figuras, tablas y símbolos

Añade `\usepackage{graphicx}` antes de `\begin{document}`. Si la imagen está en `figures/sample.png`, usa `\includegraphics[width=.6\linewidth]{figures/sample.png}`. Añade un pie que explique qué debe extraer el lector de la figura.

Para una tabla sencilla, prueba el ejemplo de abajo. Dentro de un párrafo, escribe `$\alpha + \beta$` para obtener letras griegas en modo matemático.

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

## Completar órdenes y referencias del proyecto

Las compilaciones de desarrollo posteriores a la 0.1.0 sugieren órdenes LaTeX al escribir. Pulsa **Ctrl+Espacio** para abrir las sugerencias, usa las flechas para seleccionar una y **Intro** para insertarla. Dentro de `\ref{…}`, `\cref{…}`, `\eqref{…}` y `\label{…}` se sugieren etiquetas del proyecto. `\cite{…}` ofrece claves de los archivos `.bib`, con el autor y el año junto a cada clave y el título en la sugerencia seleccionada. `\includegraphics{…}` sugiere imágenes y PDF. `\input{…}` y `\include{…}` sugieren rutas de archivos fuente.
