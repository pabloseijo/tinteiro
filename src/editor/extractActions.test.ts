import { describe, expect, it } from "vitest";
import { normalizeExtractPath, suggestExtractPath } from "./extractActions";

describe("extractActions", () => {
  it("suggests a slugified .tex path in the current file directory from a section heading", () => {
    expect(suggestExtractPath("\\section{Related Work & Baselines}\nBody", "main.tex")).toBe(
      "related-work-baselines.tex",
    );
    expect(
      suggestExtractPath("\\subsection*{Evaluación Técnica}\nTexto", "chapters/intro.tex"),
    ).toBe("chapters/evaluacion-tecnica.tex");
    expect(suggestExtractPath("Plain paragraph without heading.", "sections/a.tex")).toBe(
      "sections/extracted.tex",
    );
  });

  it("normalizes relative paths for \\input and rejects parent traversal", () => {
    expect(normalizeExtractPath("  sections\\methods  ")).toEqual({
      relPath: "sections/methods.tex",
      inputArg: "sections/methods",
    });
    expect(normalizeExtractPath("./intro.tex")).toEqual({
      relPath: "intro.tex",
      inputArg: "intro",
    });
    expect(normalizeExtractPath("../secret.tex")).toBeNull();
    expect(normalizeExtractPath("   ")).toBeNull();
  });
});
