---
title: "Compile and read the log"
---

## Recompile

Use **Recompile** or **Ctrl+Enter** (**⌘Enter** on macOS). Tinteiro saves the open files before starting the selected engine. Use the stop button to cancel an active compilation. The last successful PDF remains visible after a failed or cancelled run.

## Compilation settings

Open the settings beside **Recompile**. Each project remembers its own settings. Tectonic is the default. To use pdfLaTeX, XeLaTeX or LuaLaTeX, install a TeX distribution with `latexmk` and make it available on `PATH`. Tinteiro runs `latexmk` without project configuration scripts or shell escape.

- **Draft** checks the document and shows diagnostics while keeping the current PDF.
- **Stop at the first error** ends the run at its first error. Turn it off to collect more diagnostics in one run.
- **Recompile automatically when idle** waits for a pause in editing. With autosave off, save any pending changes first.
- **Recompile from scratch** discards temporary build files. The last successful PDF stays available while the new build runs.

## Compiler errors {#compiler-errors}

1. Open the log or select the error badge beside the PDF.
2. Start with the first error. Click an error with a source location to open the corresponding line. The editor also marks these lines in the gutter.
3. Check the command or environment named in the error. For example, an unclosed table needs a matching `\end{table}`.
4. Recompile. If the error persists, inspect the raw log for the first missing file or package.

## Warnings

Check warnings about missing references, font substitutions and lines that extend into the margin. A PDF may still be available after a build that has warnings.

## Compile files

Journals and arXiv often ask for the `.bbl` file. After a successful compile, **Menu → Export compile files (.zip)** saves the PDF with its `.aux`, `.bbl`, log and SyncTeX files.
