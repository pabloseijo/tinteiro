import { describe, expect, it } from "vitest";
import { findPdfMatches } from "./search";

describe("findPdfMatches", () => {
  it("finds case-insensitive matches across multiple pages", () => {
    const pages = ["Introduction to LaTeX and latex tools", "Conclusion without match", "LaTeX"];
    expect(findPdfMatches(pages, "latex")).toEqual([
      { page: 1, offset: 16 },
      { page: 1, offset: 26 },
      { page: 3, offset: 0 },
    ]);
  });

  it("returns empty array for blank query", () => {
    expect(findPdfMatches(["Hello world"], "   ")).toEqual([]);
  });
});
