import { describe, expect, it } from "vitest";
import { formatBibtexText } from "./bibtexActions";

describe("formatBibtexText", () => {
  it("formats fields with aligned = and sorts entries alphabetically by key", () => {
    const input = `@Article{knuth1984,
author={Donald E. Knuth},
title = {The {TeX}book},
year={1984},
}
@book{abramowitz1964,
  title = "Handbook of Mathematical Functions",
  author = "Abramowitz, Milton",
  year = 1964
}`;
    const result = formatBibtexText(input);
    expect(result).toBe(
      `@book{abramowitz1964,
  title  = "Handbook of Mathematical Functions",
  author = "Abramowitz, Milton",
  year   = 1964
}

@article{knuth1984,
  author = {Donald E. Knuth},
  title  = {The {TeX}book},
  year   = {1984}
}
`,
    );
    expect(formatBibtexText(result!)).toBeNull();
  });

  it("preserves @string and @preamble blocks at the top", () => {
    const input = `@string{j = "Journal"}\n@misc{b2025, title={B}}\n@misc{a2025, title={A}}`;
    const result = formatBibtexText(input);
    expect(result?.startsWith('@string{j = "Journal"}\n\n@misc{a2025,')).toBe(true);
  });
});
