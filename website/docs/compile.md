---
title: "Compile and read the log"
---

## Recompile

Use **Recompile** or **Ctrl+Enter** (**⌘Enter** on macOS). Tinteiro saves the open files before starting Tectonic. Use the stop button to cancel an active compilation.

## Compiler errors {#compiler-errors}

1. Open the log or select the error badge beside the PDF.
2. Start with the first error. Click an error with a source location to open the corresponding line. The editor also marks these lines in the gutter.
3. Check the command or environment named in the error. For example, an unclosed table needs a matching `\end{table}`.
4. Recompile. If the error persists, inspect the raw log for the first missing file or package.

## Warnings

Check warnings about missing references, font substitutions and lines that extend into the margin. A PDF may still be available after a build that has warnings.
