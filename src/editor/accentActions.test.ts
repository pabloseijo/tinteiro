import { EditorState } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import {
  convertLatexAccentsToUnicodeText,
  convertUnicodeToLatexText,
  latexAccentsToUnicode,
  unicodeToLatexAccents,
} from "./accentActions";

describe("accentActions", () => {
  it("converts Unicode accents and punctuation to ASCII LaTeX macros", () => {
    expect(convertUnicodeToLatexText("¡Café, niño, pingüino, façade — sí…!")).toBe(
      "!`Caf\\'{e}, ni\\~{n}o, ping\\\"{u}ino, fa\\c{c}ade --- s\\'{\\i}\\ldots{}!",
    );
  });

  it("converts LaTeX accent macros back to Unicode cleanly", () => {
    const tex = "!`Caf\\'e, ni\\~{n}o, {\\\"u}ber, fa\\c{c}ade, Stra\\ss{}e, s\\'{\\i}\\ldots{} ?`";
    expect(convertLatexAccentsToUnicodeText(tex)).toBe("¡Café, niño, über, façade, Straße, sí… ¿");
  });

  it("round-trips through EditorState selection commands", () => {
    const state = EditorState.create({
      doc: "A Coruña — México",
      selection: { anchor: 0, head: 17 },
    });
    const toLatex = state.update(unicodeToLatexAccents(state)!).state;
    expect(toLatex.doc.toString()).toBe("A Coru\\~{n}a --- M\\'{e}xico");

    const back = toLatex.update(latexAccentsToUnicode(toLatex)!).state;
    expect(back.doc.toString()).toBe("A Coruña --- México");
  });
});
