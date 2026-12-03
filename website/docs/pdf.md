---
title: "Preview and navigate a PDF"
---

## Move around the preview

Use the page selector to jump to a page. Adjust zoom in the PDF toolbar. After recompilation, the preview restores the page, zoom and position where possible.

## Jump between the PDF and the source

SyncTeX is available in development builds after 0.1.0. Compile the project, place the cursor in a typeset paragraph and use the forward arrow on the divider or **Ctrl+Alt+J** (**⌘⌥J** on macOS). Tinteiro highlights the corresponding area in the PDF at the current zoom.

Double-click a paragraph in the PDF to open its source file, including an included chapter. The reverse arrow uses the centre of the current view. The mapping reflects the last successful compilation. Recompile after editing or moving source lines.

## Prepare an accessible PDF

Use descriptive section headings, captions and link text in the source. Explain important figures in the surrounding text. If your deliverable requires a tagged PDF, check the selected TeX engine and document class, then verify the tags and reading order in the exported PDF. The Tinteiro preview displays the result but does not validate its accessibility.
