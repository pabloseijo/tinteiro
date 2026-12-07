import { EditorState } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import { deduplicateBibtexEntries, formatBibtexText, sortCitationKeys } from "./bibtexActions";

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

  it("deduplicates BibTeX entries by key keeping the richer entry", () => {
    const doc = `@article{knuth1984,\n  title = {Short}\n}\n\n@article{Knuth1984,\n  author = {Knuth},\n  title = {The TeXbook},\n  year = {1984}\n}\n\n@misc{other2025,\n  title = {Other}\n}`;
    const state = EditorState.create({ doc });
    const res = deduplicateBibtexEntries(state);
    expect(res).not.toBeNull();
    expect(res!.removed).toBe(1);
    const next = state.update(res!.spec).state.doc.toString();
    expect(next).toContain("The TeXbook");
    expect(next).not.toContain("Short");
    expect(next).toContain("other2025");
  });

  it("sorts and deduplicates citation keys inside \\cite commands", () => {
    const doc = "See \\parencite[pp. 1--5]{zhao2025, adams2020, zhao2025, brown2022}.";
    const state = EditorState.create({ doc, selection: { anchor: doc.indexOf("adams") } });
    const next = state.update(sortCitationKeys(state)!).state;
    expect(next.doc.toString()).toBe("See \\parencite[pp. 1--5]{adams2020, brown2022, zhao2025}.");
  });
});
