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

En las versiones de desarrollo posteriores a la 0.1.0, **Insertar**, en la barra del editor de un archivo LaTeX, los escribe por ti en el cursor:

- **Tabla** añade un entorno `table` con un `tabular` de dos columnas, un pie y una etiqueta.
- **Figura** muestra las imágenes y los PDF del proyecto y añade un entorno `figure` con el que elijas. Si el archivo tiene un preámbulo sin `graphicx`, añade `\usepackage{graphicx}`.
- **Símbolo** añade una orden como `\alpha` o `\leq`, dentro de `$…$` salvo que el cursor ya esté en modo matemático.

El texto seleccionado pasa a ser el pie. Los entornos van en líneas propias y el resto del archivo queda como estaba. Pulsa **Tab** para pasar del pie a la etiqueta y a las celdas de la tabla.

## Moverse por el código

- **Ctrl+F** busca y reemplaza en el archivo abierto, y **Ctrl+Alt+G** va a una línea.
- **Ctrl+Shift+[** pliega la sección o el entorno del cursor, y **Ctrl+Shift+]** lo despliega.
- El **esquema del documento**, bajo el árbol de archivos, abre el archivo de un título en su línea; consulta [Proyectos](projects.md).
- Los errores de compilación se marcan junto a su línea. Pulsa un error en el registro para abrirlo; consulta [Compilar](compile.md#compiler-errors).
- Para ir del código al PDF y volver, consulta [Vista previa del PDF](pdf.md).

En macOS, usa **⌘** en lugar de **Ctrl**; para plegar, **⌘⌥[** y **⌘⌥]**.

## Completar órdenes y referencias del proyecto

Las compilaciones de desarrollo posteriores a la 0.1.0 sugieren órdenes LaTeX al escribir. Pulsa **Ctrl+Espacio** para abrir las sugerencias, usa las flechas para seleccionar una y **Intro** para insertarla. Dentro de `\ref{…}`, `\cref{…}`, `\eqref{…}` y `\label{…}` se sugieren etiquetas del proyecto. `\cite{…}` ofrece claves de los archivos `.bib`, con el autor y el año junto a cada clave y el título en la sugerencia seleccionada. `\includegraphics{…}` sugiere imágenes y PDF. `\input{…}` y `\include{…}` sugieren rutas de archivos fuente.

## Buscar y sustituir en todo el proyecto

Abre **Buscar en el proyecto** en la barra lateral o pulsa **Ctrl+Mayús+F** (**⌘+Mayús+F** en macOS). La búsqueda usa los archivos de texto editables guardados. Selecciona un resultado para abrir su archivo en la línea indicada. Puedes distinguir mayúsculas, buscar palabras completas o activar las expresiones regulares.

Activa **Sustituir**, introduce el nuevo texto y selecciona **Vista previa**. Con expresiones regulares, `$1` inserta el primer grupo capturado. Por ejemplo, `Nota (\d+)` con `Apunte $1` cambia `Nota 12` por `Apunte 12`. Revisa los cambios y pulsa **Sustituir todo**. Guarda primero las ediciones pendientes de los archivos afectados. Si un archivo cambió en disco después de la vista previa, repite la búsqueda.

**Deshacer la última sustitución** restaura todos los archivos de la operación mientras el proyecto siga abierto. Si uno de ellos cambió después de la sustitución, se detiene antes de escribir.

## Corrección ortográfica

Abre **Ortografía** en la barra del editor de LaTeX y elige español, gallego o inglés. Los instaladores incluyen los tres diccionarios, que funcionan sin conexión. Para usar otro diccionario en un idioma, pulsa **Importar diccionario** y selecciona un archivo Hunspell `.aff` en UTF-8 con su `.dic` en la misma carpeta; sustituye al incluido. Cada proyecto recuerda el idioma elegido.

Pasa el puntero por una palabra subrayada para ver sugerencias o añadirla a `.tinteiro/dictionary.txt`. Esa lista pertenece al proyecto. El corrector omite las órdenes LaTeX, las fórmulas, las claves de cita, las etiquetas, los comentarios y el texto literal.

Los diccionarios incluidos son los de [RLA-ES para español](https://github.com/LibreOffice/dictionaries/blob/79195b017e6d70151337856c59e7d13d311d6630/es/LICENSE.md), [Proxecto Trasno para gallego](https://github.com/LibreOffice/dictionaries/blob/79195b017e6d70151337856c59e7d13d311d6630/gl/README) y [SCOWL para inglés](https://github.com/LibreOffice/dictionaries/blob/79195b017e6d70151337856c59e7d13d311d6630/en/README_en_US.txt).
