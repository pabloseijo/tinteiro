import { Compartment, EditorState } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import {
  buildVisualDecorations,
  findVisualSpans,
  visualDecorationsField,
  visualModeExtension,
} from "./visualMode";

const SAMPLE = [
  "\\documentclass{article}",
  "\\newcommand{\\custom}[1]{#1}",
  "\\begin{document}",
  "% \\section{Commented}",
  "\\section{Introduction}",
  "Text with \\textbf{bold}, \\emph{italic}, \\texttt{code}, and $E=mc^2$.",
  "$$a^2 + b^2 = c^2$$",
  "\\includegraphics[width=0.5\\textwidth]{figs/chart.pdf}",
  "\\item Point one",
  "\\custom{raw}",
  "\\end{document}",
].join("\n");

function countDecorations(state: EditorState): number {
  const set = state.field(visualDecorationsField, false);
  if (!set) return 0;
  let count = 0;
  const iter = set.iter();
  while (iter.value) {
    count++;
    iter.next();
  }
  return count;
}

describe("visualMode", () => {
  it("projects body constructs while leaving preamble, comments, and custom macros untouched", () => {
    const spans = findVisualSpans(SAMPLE);
    const kinds = spans.map((s) => s.kind);
    expect(kinds).toContain("heading");
    expect(kinds).toContain("bold");
    expect(kinds).toContain("italic");
    expect(kinds).toContain("code");
    expect(kinds).toContain("inline-math");
    expect(kinds).toContain("display-math");
    expect(kinds).toContain("figure");
    expect(kinds).toContain("list-item");

    const headingTexts = spans
      .filter((s) => s.kind === "heading")
      .map((s) => SAMPLE.slice(s.innerFrom, s.innerTo));
    expect(headingTexts).toEqual(["Introduction"]);
  });

  it("toggles Source <-> Visual with zero document byte drift and reveals raw LaTeX at cursor", () => {
    const compartment = new Compartment();
    let state = EditorState.create({
      doc: SAMPLE,
      selection: { anchor: 0 },
      extensions: [compartment.of([])],
    });

    // Enable visual mode via compartment reconfiguration.
    state = state.update({ effects: compartment.reconfigure(visualModeExtension()) }).state;
    expect(state.doc.toString()).toBe(SAMPLE);
    const fullCount = countDecorations(state);
    expect(fullCount).toBeGreaterThan(5);

    // Moving cursor inside `$E=mc^2$` reveals raw LaTeX by omitting its decoration.
    const mathPos = SAMPLE.indexOf("E=mc^2");
    const revealedState = state.update({ selection: { anchor: mathPos } }).state;
    expect(countDecorations(revealedState)).toBe(fullCount - 1);

    // Disabling visual mode restores raw view with zero document changes.
    const backToSource = revealedState.update({ effects: compartment.reconfigure([]) }).state;
    expect(backToSource.doc.toString()).toBe(SAMPLE);
    expect(buildVisualDecorations(backToSource).size).toBeGreaterThan(0);
  });
});
