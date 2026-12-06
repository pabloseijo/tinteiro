import { describe, expect, it } from "vitest";
import { findCiteKeyAt } from "./citeHover";

describe("findCiteKeyAt", () => {
  it("resolves individual keys inside single and multi-key citations", () => {
    const line = "See \\parencite[p. 4]{knuth1984, lamport1994} for details.";
    const first = findCiteKeyAt(line, line.indexOf("knuth") + 2);
    expect(first?.key).toBe("knuth1984");
    expect(line.slice(first!.from, first!.to)).toBe("knuth1984");

    const second = findCiteKeyAt(line, line.indexOf("lamport") + 3);
    expect(second?.key).toBe("lamport1994");
    expect(line.slice(second!.from, second!.to)).toBe("lamport1994");
  });

  it("ignores prose outside braces and commented-out citations", () => {
    const line = "Prose % \\cite{hidden2026}";
    expect(findCiteKeyAt(line, 2)).toBeNull();
    expect(findCiteKeyAt(line, line.indexOf("hidden") + 1)).toBeNull();
  });
});
