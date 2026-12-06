import { CompletionContext, type CompletionResult } from "@codemirror/autocomplete";
import { EditorState } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import { latexCompletion } from "./completion";

const source = latexCompletion(() => ({
  labels: [{ value: "sec:methods", file: "chapter.tex", line: 12 }],
  bibliography: [
    { key: "garcia2025", author: "María García", year: "2025", title: "Notes on LaTeX" },
  ],
  tex: ["capítulos/datos.tex"],
  graphics: ["figures/sample.png", "figures/curve.pdf"],
}));

function complete(text: string, readOnly = false) {
  const pos = text.indexOf("|");
  const document = text.replace("|", "");
  const state = EditorState.create({
    doc: document,
    extensions: EditorState.readOnly.of(readOnly),
  });
  return source(new CompletionContext(state, pos, true)) as CompletionResult | null;
}

describe("LaTeX completions", () => {
  it("completes commands in source and leaves comments, literal examples and read-only files alone", () => {
    expect(complete("\\sect|")?.options).toContainEqual({ label: "\\section", type: "function" });
    expect(complete("% \\sec|")).toBeNull();
    expect(complete("\\verb+\\sec|+")).toBeNull();
    expect(complete("\\\\sec|")).toBeNull();
    expect(complete("\\% \\sec|")).not.toBeNull();
    expect(complete("\\sec|", true)).toBeNull();
  });

  it("completes only the current citation key and displays the bibliography metadata", () => {
    const text = "\\parencite[compare][p. 7]{earlier, gar|bage, later}";
    const result = complete(text);
    expect(text.replace("|", "").slice(result?.from, result?.to)).toBe("garbage");
    expect(result?.options).toEqual([
      {
        label: "garcia2025",
        detail: "María García · 2025",
        info: "Notes on LaTeX",
        type: "reference",
      },
    ]);
  });

  it.each(["ref", "cref", "eqref", "label"])("uses project labels in %s", (command) => {
    expect(complete(`\\${command}{sec:|}`)?.options[0]?.label).toBe("sec:methods");
  });

  it("completes wrapped citation lists while leaving other keys in place", () => {
    const text = "\\cite{one,\n  gar|, three}";
    const result = complete(text);
    expect(text.replace("|", "").slice(result?.from, result?.to)).toBe("gar");
    expect(result?.options[0]?.label).toBe("garcia2025");
    expect(complete("% \\cite{one,\n  gar|, three}")).toBeNull();
  });

  it("uses the matching file type for graphics and includes", () => {
    expect(
      complete("\\includegraphics[width=2cm]{fig|}")?.options.map(({ label }) => label),
    ).toEqual(["figures/sample.png", "figures/curve.pdf"]);
    expect(complete("\\input{cap|}")?.options.map(({ label }) => label)).toEqual([
      "capítulos/datos.tex",
    ]);
    expect(complete("\\include{cap|}")?.options.map(({ label }) => label)).toEqual([
      "capítulos/datos.tex",
    ]);
  });

  it("completes LaTeX environments in \\begin and \\end and packages in \\usepackage", () => {
    expect(complete("\\begin{ali|}")?.options).toContainEqual({ label: "align*", type: "class" });
    expect(complete("\\end{fig|}")?.options).toContainEqual({ label: "figure", type: "class" });
    const pkg = complete("\\usepackage[utf8]{amsmath, book|}");
    expect(pkg?.options).toContainEqual({ label: "booktabs", type: "namespace" });
    expect("\\usepackage[utf8]{amsmath, book}".slice(pkg?.from, pkg?.to)).toBe("book");
  });

  it("completes LaTeX math symbols and operators with Unicode previews", () => {
    expect(complete("\\alp|")?.options).toContainEqual({
      label: "\\alpha",
      detail: "α",
      type: "constant",
    });
    expect(complete("\\inft|")?.options).toContainEqual({
      label: "\\infty",
      detail: "∞",
      type: "constant",
    });
  });
});
