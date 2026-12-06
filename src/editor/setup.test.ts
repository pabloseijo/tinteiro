import { EditorState } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import { completeEnvironment, continueListItem } from "./setup";

describe("environment completion", () => {
  it("uses the existing closing brace and places the cursor inside", () => {
    const state = EditorState.create({ doc: "  \\begin{align*}" });
    const pos = state.doc.length - 1;
    const completion = completeEnvironment(state, pos, pos);
    expect(completion).not.toBeNull();
    const next = state.update(completion!).state;
    expect(next.doc.toString()).toBe("  \\begin{align*}\n  \n  \\end{align*}");
    expect(next.selection.main.head).toBe(next.doc.line(2).to);
  });

  it("leaves an existing closing marker alone", () => {
    const state = EditorState.create({ doc: "\\begin{itemize\n\\item Hi\n\\end{itemize}" });
    const pos = state.doc.line(1).to;
    expect(completeEnvironment(state, pos, pos)).toBeNull();
  });
});

describe("list item continuation", () => {
  it("inserts an indented \\item on Enter after a non-empty item", () => {
    const doc = "  \\item First point";
    const state = EditorState.create({ doc, selection: { anchor: doc.length } });
    const spec = continueListItem(state);
    expect(spec).not.toBeNull();
    const next = state.update(spec!).state;
    expect(next.doc.toString()).toBe("  \\item First point\n  \\item ");
    expect(next.selection.main.head).toBe(next.doc.length);
  });

  it("clears an empty \\item line on Enter to exit the list", () => {
    const doc = "  \\item ";
    const state = EditorState.create({ doc, selection: { anchor: doc.length } });
    const spec = continueListItem(state);
    expect(spec).not.toBeNull();
    const next = state.update(spec!).state;
    expect(next.doc.toString()).toBe("  ");
    expect(next.selection.main.head).toBe(2);
  });

  it("ignores normal prose lines", () => {
    const doc = "Just a normal paragraph.";
    const state = EditorState.create({ doc, selection: { anchor: doc.length } });
    expect(continueListItem(state)).toBeNull();
  });
});
