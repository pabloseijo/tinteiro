import { describe, expect, it } from "vitest";
import { findDuplicateLabels, findUnresolvedRefs } from "./refDiagnostics";

describe("findUnresolvedRefs", () => {
  it("flags undefined label keys while accepting known ones", () => {
    const doc = "See \\ref{sec:intro} and \\cref{sec:intro, eq:missing}.\n% \\ref{ignored}";
    const hits = findUnresolvedRefs(doc, new Set(["sec:intro"]), new Set());
    expect(hits).toHaveLength(1);
    expect(hits[0]?.kind).toBe("ref");
    expect(hits[0]?.key).toBe("eq:missing");
    expect(doc.slice(hits[0]!.from, hits[0]!.to)).toBe("eq:missing");
  });

  it("flags undefined citations when a bibliography is indexed and skips them when empty", () => {
    const doc = "As shown in \\parencite{knuth1984, ghost2026}.";
    expect(findUnresolvedRefs(doc, new Set(), new Set())).toEqual([]);
    const hits = findUnresolvedRefs(doc, new Set(), new Set(["knuth1984"]));
    expect(hits).toHaveLength(1);
    expect(hits[0]?.kind).toBe("cite");
    expect(hits[0]?.key).toBe("ghost2026");
    expect(doc.slice(hits[0]!.from, hits[0]!.to)).toBe("ghost2026");
  });

  it("detects and flags duplicate \\label definitions", () => {
    const dups = findDuplicateLabels([
      { value: "eq:one" },
      { value: "eq:two" },
      { value: "eq:one" },
    ]);
    expect([...dups]).toEqual(["eq:one"]);
    const doc = "\\label{eq:one}\n\\label{eq:two}\n\\label{eq:one}";
    const hits = findUnresolvedRefs(doc, new Set(["eq:one", "eq:two"]), new Set(), dups);
    expect(hits).toHaveLength(2);
    expect(hits.every((h) => h.kind === "duplicateLabel" && h.key === "eq:one")).toBe(true);
    expect(doc.slice(hits[0]!.from, hits[0]!.to)).toBe("eq:one");
  });
});
