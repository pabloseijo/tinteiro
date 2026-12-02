import { EditorState } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import { completeEnvironment } from "./setup";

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
