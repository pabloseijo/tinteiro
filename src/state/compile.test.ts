import { describe, expect, it } from "vitest";
import { downloadCount } from "./compile.svelte";

describe("compile progress", () => {
  it("counts the files Tectonic downloads, not other notes", () => {
    const log = [
      "note: downloading index.gz",
      "note: downloading latex.ltx",
      "note: Running TeX ...",
      "warning: not downloading anything",
      "note: downloading cvpr.sty",
    ].join("\n");
    expect(downloadCount(log)).toBe(3);
    expect(downloadCount("note: Running TeX ...")).toBe(0);
  });
});
