import { EditorState } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import { findLabelKeyAt, renameLatexLabelInState } from "./renameLabel";

describe("renameLabel", () => {
  const sample = [
    "\\section{Methods}\\label{sec:old}",
    "As shown in \\ref{sec:old} and \\cref{fig:a, sec:old, eq:1}.",
    "% Ignored comment \\ref{sec:old}",
    "See also \\autoref{sec:old} and \\label{sec:other}.",
  ].join("\n");

  it("detects the label key under the cursor in \\label, \\ref, and multi-key \\cref", () => {
    expect(findLabelKeyAt(sample, sample.indexOf("sec:old") + 3)).toBe("sec:old");
    expect(findLabelKeyAt(sample, sample.indexOf("sec:old, eq:1") + 2)).toBe("sec:old");
    expect(findLabelKeyAt(sample, sample.indexOf("fig:a") + 1)).toBe("fig:a");
    expect(findLabelKeyAt(sample, sample.indexOf("As shown"))).toBeNull();
  });

  it("renames all non-commented label and reference occurrences atomically", () => {
    const state = EditorState.create({ doc: sample });
    const res = renameLatexLabelInState(state, "sec:old", "sec:methods");
    expect(res).not.toBeNull();
    expect(res!.count).toBe(4);
    const next = state.update(res!.spec).state.doc.toString();
    expect(next).toBe(
      [
        "\\section{Methods}\\label{sec:methods}",
        "As shown in \\ref{sec:methods} and \\cref{fig:a, sec:methods, eq:1}.",
        "% Ignored comment \\ref{sec:old}",
        "See also \\autoref{sec:methods} and \\label{sec:other}.",
      ].join("\n"),
    );

    expect(renameLatexLabelInState(state, "sec:old", "bad key")).toBeNull();
    expect(renameLatexLabelInState(state, "sec:old", "sec:old")).toBeNull();
  });
});
