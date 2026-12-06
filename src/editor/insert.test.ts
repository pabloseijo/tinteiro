import { EditorState, type TransactionSpec, type Transaction } from "@codemirror/state";
import type { EditorView } from "@codemirror/view";
import { describe, expect, it } from "vitest";
import {
  buildLatexTable,
  figureTemplate,
  inMath,
  insertSnippet,
  missingPackage,
  safeFigurePath,
  symbolText,
  tableTemplate,
} from "./insert";

function run(text: string, template: string, packageName?: string): string {
  const [before = "", selected = "", after = ""] = text.split("|");
  let state = EditorState.create({
    doc: before + selected + after,
    selection: { anchor: before.length, head: before.length + selected.length },
  });
  const view = {
    get state() {
      return state;
    },
    dispatch(change: Transaction | TransactionSpec) {
      state = "startState" in change ? change.state : state.update(change).state;
    },
    focus() {},
  } as unknown as EditorView;
  insertSnippet(view, template, packageName);
  return state.doc.toString();
}

describe("writing tools", () => {
  it("replaces the selection with a figure, keeps it as caption and adds graphicx", () => {
    const doc = "\\documentclass{article}\n\\begin{document}\nA |Sales {2025}| B\n\\end{document}";
    expect(run(doc, figureTemplate("figs/my plot.pdf", "Sales {2025}"), "graphicx")).toBe(
      [
        "\\documentclass{article}",
        "\\usepackage{graphicx}",
        "\\begin{document}",
        "A ",
        "\\begin{figure}[htbp]",
        "  \\centering",
        "  \\includegraphics[width=\\linewidth]{figs/my plot.pdf}",
        "  \\caption{Sales {2025}}",
        "  \\label{fig:my-plot}",
        "\\end{figure}",
        " B",
        "\\end{document}",
      ].join("\n"),
    );
  });

  it("leaves an existing package and a chapter file without a preamble alone", () => {
    const doc = "\\usepackage[draft]{xcolor,graphicx}\n\\begin{document}\n|x|\n";
    expect(missingPackage(doc, "graphicx")).toBeNull();
    expect(missingPackage("% \\usepackage{graphicx}\n\\begin{document}", "graphicx")).toEqual({
      at: 24,
      text: "\\usepackage{graphicx}\n",
    });
    expect(run("Intro |x| end", tableTemplate("x"), "graphicx")).toContain(
      "Intro \n\\begin{table}[htbp]",
    );
    expect(run("Intro |x| end", tableTemplate("x"))).toContain(
      "\\caption{x}\n  \\label{tab:}\n\\end{table}\n end",
    );
    expect(run("|x|", tableTemplate("x"))).toMatch(/^\\begin\{table\}.*\\end\{table\}$/s);
  });

  it("wraps a symbol in math only outside math", () => {
    expect(symbolText("\\alpha", "Text ")).toBe("$\\alpha$");
    expect(symbolText("\\alpha", "Text $x + ")).toBe("\\alpha");
    expect(inMath("$a$ and \\$ and \\(b\\) ")).toBe(false);
    expect(inMath("\\begin{align*}\n x &= ")).toBe(true);
    expect(inMath("\\[ a \\] % \\[ \n")).toBe(false);
    expect(inMath("\\begin{align}\n a \\\\[2pt] b ")).toBe(true);
  });

  it("builds a booktabs LaTeX table with escaped cells and bold header", () => {
    const tex = buildLatexTable({
      rows: [
        ["Method", "Score %"],
        ["FastTeX", "99_1"],
      ],
      alignments: ["l", "r"],
      booktabs: true,
      headerRow: true,
      caption: "Results & metrics",
      label: "results",
    });
    expect(tex).toContain("\\begin{tabular}{lr}");
    expect(tex).toContain("\\toprule");
    expect(tex).toContain("\\textbf{Method} & \\textbf{Score \\%} \\\\");
    expect(tex).toContain("\\midrule");
    expect(tex).toContain("FastTeX & 99\\_1 \\\\");
    expect(tex).toContain("\\bottomrule");
    expect(tex).toContain("\\caption{Results \\& metrics}");
    expect(tex).toContain("\\label{tab:results}");
  });

  it("sanitizes dropped figure filenames and rejects unsupported types", () => {
    expect(safeFigurePath("Gráfica Final (2026).PNG", "image/png", "ab12")).toBe(
      "figures/grafica-final-2026-ab12.png",
    );
    expect(safeFigurePath("diagram.pdf", "application/pdf", "cd34")).toBe(
      "figures/diagram-cd34.pdf",
    );
    expect(safeFigurePath("notes.txt", "text/plain", "ef56")).toBeNull();
  });
});
