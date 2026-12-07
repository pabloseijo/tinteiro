import { describe, expect, it } from "vitest";
import { countLatexStats, stripLatexToPlainText } from "./wordCount";

describe("countLatexStats", () => {
  it("ignores preamble, comments, and citations while counting prose", () => {
    const tex = `\\documentclass{article}
\\usepackage{amsmath}
\\title{Ignored preamble title}
\\begin{document}
% This comment should not count
\\section{Introduction}
This is a \\textbf{simple} test with \\cite{knuth1984} and \\ref{fig:one}.
\\end{document}
Ignored trailing notes`;
    const stats = countLatexStats(tex);
    expect(stats.words).toBe(8); // Introduction + This is a simple test with and
    expect(stats.lines).toBe(9);
    expect(stats.mathBlocks).toBe(0);
  });

  it("counts math blocks separately and preserves Unicode words", () => {
    const tex = `A ecuación $E = mc^2$ e:
\\[
  \\int_0^1 x\\,dx = \\frac{1}{2}
\\]
Con \\href{https://example.org}{ligazón pública} e 50\\% de éxito.`;
    const stats = countLatexStats(tex);
    expect(stats.mathBlocks).toBe(2);
    // A, ecuación, e, Con, ligazón, pública, e, 50, de, éxito = 10 words
    expect(stats.words).toBe(10);
  });

  it("handles empty documents cleanly", () => {
    expect(countLatexStats("")).toEqual({ words: 0, chars: 0, lines: 1, mathBlocks: 0 });
  });
});

describe("stripLatexToPlainText", () => {
  it("strips preamble, comments, and LaTeX markup while preserving paragraphs and list items", () => {
    const tex = [
      "\\documentclass{article}",
      "\\begin{document}",
      "% Ignored comment",
      "\\section{Abstract}",
      "We present \\textbf{Tinteiro} --- a ``fast'' editor with 100\\% local privacy \\cite{ref2026}.",
      "",
      "\\begin{itemize}",
      "  \\item First \\emph{point} with \\href{https://tinteiro.org}{docs}",
      "  \\item Second point",
      "\\end{itemize}",
      "\\end{document}",
    ].join("\n");

    expect(stripLatexToPlainText(tex)).toBe(
      [
        "Abstract",
        'We present Tinteiro — a "fast" editor with 100% local privacy.',
        "",
        "- First point with docs",
        "- Second point",
      ].join("\n"),
    );
  });
});
