import { EditorState } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import { insertTodayDate, sortSelectedLines, trimTrailingWhitespace } from "./textActions";

describe("editor text actions", () => {
  it("sorts selected lines case-insensitively and preserves surrounding lines", () => {
    const doc =
      "\\usepackage{tikz}\n\\usepackage{amsmath}\n\\usepackage{booktabs}\n\\begin{document}";
    const state = EditorState.create({
      doc,
      selection: { anchor: 0, head: doc.indexOf("\\begin") - 1 },
    });
    const tr = sortSelectedLines(state);
    expect(tr).not.toBeNull();
    const next = state.update(tr!).state;
    expect(next.doc.toString()).toBe(
      "\\usepackage{amsmath}\n\\usepackage{booktabs}\n\\usepackage{tikz}\n\\begin{document}",
    );
  });

  it("trims trailing spaces and tabs across the whole document", () => {
    const state = EditorState.create({ doc: "alpha   \nbeta\t \ngamma" });
    const tr = trimTrailingWhitespace(state);
    expect(tr).not.toBeNull();
    expect(state.update(tr!).state.doc.toString()).toBe("alpha\nbeta\ngamma");
    expect(trimTrailingWhitespace(state.update(tr!).state)).toBeNull();
  });

  it("inserts an ISO YYYY-MM-DD date at the cursor", () => {
    const state = EditorState.create({ doc: "\\date{}", selection: { anchor: 6 } });
    const tr = insertTodayDate(state, new Date(2026, 11, 7));
    expect(tr).not.toBeNull();
    expect(state.update(tr!).state.doc.toString()).toBe("\\date{2026-12-07}");
  });
});
