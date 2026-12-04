---
title: "Preview and navigate a PDF"
---

## Move around the preview

Use the page selector to jump to a page. Adjust zoom in the PDF toolbar. After recompilation, the preview restores the page, zoom and position where possible.

## Jump between the PDF and the source

SyncTeX is available in development builds after 0.1.0. Compile the project, place the cursor in a typeset paragraph and use the forward arrow on the divider or **Ctrl+Alt+J** (**⌘⌥J** on macOS). Tinteiro highlights the corresponding area in the PDF at the current zoom.

Double-click a paragraph in the PDF to open its source file, including an included chapter. The reverse arrow uses the centre of the current view. The mapping reflects the last successful compilation. Recompile after editing or moving source lines.

## Prepare an accessible PDF

Use descriptive section headings, captions and link text in the source. Explain important figures in the surrounding text, and give each image a short text alternative with the `alt` key:

```latex
\includegraphics[width=.6\linewidth, alt={Bar chart: sales doubled from 2024 to 2025}]{figures/sales.png}
```

If your deliverable requires a tagged PDF, add this line before `\documentclass` and compile with LuaLaTeX through latexmk, from TeX Live 2025 or later:

```latex
\DocumentMetadata{lang=en, pdfstandard=ua-2, tagging=on}
```

The bundled Tectonic engine uses an older LaTeX that does not recognise `\DocumentMetadata`, so it stops at that line. Not every package and document class supports tagging yet. Verify the tags and reading order in the exported PDF with an accessibility checker. The Tinteiro preview shows the result but does not check its accessibility.
