import { EditorState } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import { convertMarkdownToLatex, markdownToLatexText } from "./markdownToLatex";

describe("markdownToLatex", () => {
  it("converts headings, inline styles, links, code, and lists while preserving math", () => {
    const md = [
      "# Introduction",
      "## Key *Findings*",
      "",
      "We saw **strong** results in `my_var` with $a * b + c$ and [Tinteiro](https://tinteiro.org).",
      "",
      "- First **point**",
      "- Second *point*",
      "",
      "1. Step one",
      "2. Step two",
    ].join("\n");

    const expected = [
      "\\section{Introduction}",
      "\\subsection{Key \\emph{Findings}}",
      "",
      "We saw \\textbf{strong} results in \\texttt{my\\_var} with $a * b + c$ and \\href{https://tinteiro.org}{Tinteiro}.",
      "",
      "\\begin{itemize}",
      "  \\item First \\textbf{point}",
      "  \\item Second \\emph{point}",
      "\\end{itemize}",
      "",
      "\\begin{enumerate}",
      "  \\item Step one",
      "  \\item Step two",
      "\\end{enumerate}",
    ].join("\n");

    expect(markdownToLatexText(md)).toBe(expected);
  });

  it("converts fenced code blocks to verbatim without touching code inside", () => {
    const md = "```python\nx = **not_bold**\n```";
    expect(markdownToLatexText(md)).toBe("\\begin{verbatim}\nx = **not_bold**\n\\end{verbatim}");
  });

  it("operates on the current line when selection is empty and returns null on plain LaTeX", () => {
    const state = EditorState.create({
      doc: "## Methods",
      selection: { anchor: 3 },
    });
    const next = state.update(convertMarkdownToLatex(state)!).state;
    expect(next.doc.toString()).toBe("\\subsection{Methods}");

    const plainLatex = EditorState.create({
      doc: "\\section*{Already LaTeX}",
      selection: { anchor: 5 },
    });
    expect(convertMarkdownToLatex(plainLatex)).toBeNull();
  });
});
