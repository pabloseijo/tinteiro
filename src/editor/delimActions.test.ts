import { EditorState } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import { cycleLatexDelimiters } from "./delimActions";

describe("cycleLatexDelimiters", () => {
  it("cycles plain parentheses through left/right and big/Big/bigg/Bigg back to plain", () => {
    let state = EditorState.create({
      doc: "$\\frac{a}{b} + (x + y)$",
      selection: { anchor: 18 },
    });

    const expected = [
      "$\\frac{a}{b} + \\left(x + y\\right)$",
      "$\\frac{a}{b} + \\bigl(x + y\\bigr)$",
      "$\\frac{a}{b} + \\Bigl(x + y\\Bigr)$",
      "$\\frac{a}{b} + \\biggl(x + y\\biggr)$",
      "$\\frac{a}{b} + \\Biggl(x + y\\Biggr)$",
      "$\\frac{a}{b} + (x + y)$",
    ];

    for (const target of expected) {
      const spec = cycleLatexDelimiters(state);
      expect(spec).not.toBeNull();
      state = state.update(spec!).state;
      expect(state.doc.toString()).toBe(target);
      state = EditorState.create({
        doc: state.doc.toString(),
        selection: { anchor: state.doc.toString().indexOf("x + y") + 2 },
      });
    }
  });

  it("handles nested delimiters and escaped braces without touching \\( \\) math delimiters", () => {
    const doc = "\\( \\{ a + [b + c] \\} \\)";
    const inner = EditorState.create({ doc, selection: { anchor: doc.indexOf("b + c") } });
    const nextInner = inner.update(cycleLatexDelimiters(inner)!).state;
    expect(nextInner.doc.toString()).toBe("\\( \\{ a + \\left[b + c\\right] \\} \\)");

    const outer = EditorState.create({ doc, selection: { anchor: doc.indexOf("a +") } });
    const nextOuter = outer.update(cycleLatexDelimiters(outer)!).state;
    expect(nextOuter.doc.toString()).toBe("\\( \\left\\{ a + [b + c] \\right\\} \\)");

    const onlyMathDelim = EditorState.create({ doc: "\\( x \\)", selection: { anchor: 3 } });
    expect(cycleLatexDelimiters(onlyMathDelim)).toBeNull();
  });
});
