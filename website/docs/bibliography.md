---
title: "Bibliography basics"
---

## Cite a source

Save the example below in `references.bib`. Use `\cite{sample2026}` in your text. With BibTeX, put `\bibliographystyle{plain}` and `\bibliography{references}` before `\end{document}`, then recompile.

## Check unresolved citations

Check that the citation key matches exactly and that the bibliography file is in the expected folder. Inspect the compiler log if a citation still appears as a question mark.

```bibtex
@book{sample2026,
  author = {Ada Sample},
  title = {Notes on Field Measurements},
  publisher = {Example Press},
  year = {2026}
}
```
