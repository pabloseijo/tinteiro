import { describe, expect, it } from "vitest";
import { countLatexStats } from "./wordCount";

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
