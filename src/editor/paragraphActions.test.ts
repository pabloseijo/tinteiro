import { EditorState } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import {
  reflowLatexParagraph,
  stripLatexComments,
  stripLatexCommentsText,
  wrapLatexProse,
} from "./paragraphActions";

describe("paragraphActions", () => {
  it("reflows a prose paragraph at 80 columns without breaking math or command arguments", () => {
    const input =
      "  We evaluate our approach on standard benchmarks with $a + b = c$ and \\cite{smith2024, jones2025} across multiple environments.";
    const wrapped = wrapLatexProse(input, 50, "  ");
    const lines = wrapped.split("\n");
    expect(lines.length).toBeGreaterThan(2);
    expect(lines.every((l) => l.startsWith("  "))).toBe(true);
    expect(wrapped).toContain("$a + b = c$");
    expect(wrapped).toContain("\\cite{smith2024, jones2025}");

    const doc = "\\section{Intro}\nShort line one\nand short line two.\n\nNext paragraph.";
    const state = EditorState.create({
      doc,
      selection: { anchor: doc.indexOf("Short") + 2 },
    });
    const next = state.update(reflowLatexParagraph(state, 80)!).state;
    expect(next.doc.toString()).toBe(
      "\\section{Intro}\nShort line one and short line two.\n\nNext paragraph.",
    );
  });

  it("strips LaTeX comments while preserving escaped percent signs and verbatim blocks", () => {
    const tex = [
      "% Full-line comment to remove",
      "We achieved 95\\% accuracy % inline note",
      "\\begin{verbatim}",
      "% keep this verbatim comment",
      "\\end{verbatim}",
      "Done.",
    ].join("\n");

    expect(stripLatexCommentsText(tex)).toBe(
      [
        "We achieved 95\\% accuracy",
        "\\begin{verbatim}",
        "% keep this verbatim comment",
        "\\end{verbatim}",
        "Done.",
      ].join("\n"),
    );

    const state = EditorState.create({ doc: tex });
    const next = state.update(stripLatexComments(state)!).state;
    expect(next.doc.toString()).not.toContain("inline note");
    expect(next.doc.toString()).toContain("95\\% accuracy");
  });
});
