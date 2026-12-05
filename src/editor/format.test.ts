import { EditorState } from "@codemirror/state";
import type { EditorView } from "@codemirror/view";
import { describe, expect, it } from "vitest";
import { applyFormat, insertList, toggleLatexComment, wrapSelection } from "./format";

function makeMockView(doc: string, anchor: number, head = anchor) {
  let state = EditorState.create({ doc, selection: { anchor, head } });
  const view = {
    get state() {
      return state;
    },
    dispatch(spec: Parameters<EditorState["update"]>[0]) {
      state = state.update(spec).state;
    },
    focus() {},
  } as unknown as EditorView;
  return { view, text: () => state.doc.toString(), sel: () => state.selection.main };
}

describe("LaTeX formatting commands", () => {
  it("wraps and unwraps selected text cleanly", () => {
    const m = makeMockView("Hello world", 6, 11);
    wrapSelection(m.view, "\\textbf{", "}");
    expect(m.text()).toBe("Hello \\textbf{world}");
    expect(m.sel().from).toBe(14);
    expect(m.sel().to).toBe(19);

    // Second invocation toggles it back off.
    wrapSelection(m.view, "\\textbf{", "}");
    expect(m.text()).toBe("Hello world");
  });

  it("toggles % line comments on multi-line selections", () => {
    const m = makeMockView("Line one\nLine two", 0, 17);
    toggleLatexComment(m.view);
    expect(m.text()).toBe("% Line one\n% Line two");
    toggleLatexComment(m.view);
    expect(m.text()).toBe("Line one\nLine two");
  });

  it("wraps selected lines into an itemize list and supports inline math", () => {
    const m = makeMockView("Alpha\nBeta", 0, 10);
    insertList(m.view, "itemize");
    expect(m.text()).toBe("\\begin{itemize}\n  \\item Alpha\n  \\item Beta\n\\end{itemize}");

    const math = makeMockView("E=mc^2", 0, 6);
    applyFormat(math.view, "inlineMath");
    expect(math.text()).toBe("$E=mc^2$");
  });
});
