import { describe, expect, it } from "vitest";
import { findRefTargetAt, resolveIncludePath } from "./refHover";

describe("findRefTargetAt", () => {
  it("finds a label key inside \\ref and \\eqref", () => {
    const line = "See Section \\ref{sec:intro} and \\eqref{eq:euler}.";
    expect(findRefTargetAt(line, line.indexOf("sec:intro") + 2)?.key).toBe("sec:intro");
    expect(findRefTargetAt(line, line.indexOf("eq:euler") + 3)?.key).toBe("eq:euler");
  });

  it("picks the exact key in comma-separated \\cref lists", () => {
    const line = "From \\cref{fig:one, fig:two}, we conclude.";
    expect(findRefTargetAt(line, line.indexOf("fig:one") + 1)?.key).toBe("fig:one");
    expect(findRefTargetAt(line, line.indexOf("fig:two") + 2)?.key).toBe("fig:two");
  });

  it("finds \\input and \\include targets", () => {
    const line = "\\input{chapters/methods}";
    const hit = findRefTargetAt(line, line.indexOf("chapters") + 4);
    expect(hit?.kind).toBe("include");
    expect(hit?.key).toBe("chapters/methods");
  });

  it("ignores commented references", () => {
    const line = "% \\ref{sec:hidden}";
    expect(findRefTargetAt(line, line.indexOf("sec:hidden") + 2)).toBeNull();
  });
});

describe("resolveIncludePath", () => {
  const files = ["main.tex", "chapters/intro.tex", "chapters/methods.tex"];

  it("resolves extensionless and explicit .tex paths", () => {
    expect(resolveIncludePath("chapters/intro", files)).toBe("chapters/intro.tex");
    expect(resolveIncludePath("./chapters/methods.tex", files)).toBe("chapters/methods.tex");
    expect(resolveIncludePath("missing", files)).toBeNull();
  });
});
