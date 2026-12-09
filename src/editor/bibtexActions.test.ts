import { EditorState } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import {
  deduplicateBibtexEntries,
  extractUniqueCiteKeys,
  formatBibtexText,
  normalizeBibtexDoi,
  normalizeBibtexMonths,
  normalizeBibtexPages,
  protectBibtexAcronyms,
  sortCitationKeys,
  stripBibtexUrlWhenDoi,
  stripNoisyBibtexFields,
} from "./bibtexActions";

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

  it("strips noisy Zotero/Mendeley BibTeX fields and normalizes DOI URLs", () => {
    const doc = [
      "@article{smith2024,",
      "  author = {Smith, Jane},",
      "  title = {A Study},",
      "  abstract = {Long abstract...},",
      "  file = {:smith2024.pdf:PDF},",
      "  bdsk-url-1 = {https://example.com},",
      "  doi = {https://doi.org/10.1234/study.2024},",
      "  year = {2024}",
      "}",
    ].join("\n");

    const s1 = EditorState.create({ doc });
    const stripped = stripNoisyBibtexFields(s1)!;
    expect(stripped.removed).toBe(3);
    const s2 = s1.update(stripped.spec).state;
    expect(s2.doc.toString()).not.toContain("abstract");
    expect(s2.doc.toString()).not.toContain("bdsk-url-1");

    const normed = normalizeBibtexDoi(s2)!;
    expect(normed.updated).toBe(1);
    const s3 = s2.update(normed.spec).state;
    expect(s3.doc.toString()).toContain("doi    = {10.1234/study.2024}");
  });

  it("protects BibTeX title acronyms and normalizes page ranges to en-dashes", () => {
    const doc = [
      "@inproceedings{lee2025,",
      "  title = {Fast LLM training on {GPU} with PyTorch and LaTeX},",
      "  pages = {10-25}",
      "}",
    ].join("\n");

    const s1 = EditorState.create({ doc });
    const prot = protectBibtexAcronyms(s1)!;
    expect(prot.updated).toBe(3);
    const s2 = s1.update(prot.spec).state;
    expect(s2.doc.toString()).toContain(
      "title = {Fast {LLM} training on {GPU} with {PyTorch} and {LaTeX}}",
    );

    const pages = normalizeBibtexPages(s2)!;
    expect(pages.updated).toBe(1);
    const s3 = s2.update(pages.spec).state;
    expect(s3.doc.toString()).toContain("pages = {10--25}");
  });

  it("extracts unique sorted citation keys from TeX documents and BibTeX files", () => {
    const tex =
      "See \\cite{zhao2025, adams2020} and \\parencite{adams2020, brown2022}. % \\cite{ignored}";
    const resTex = extractUniqueCiteKeys(EditorState.create({ doc: tex }))!;
    expect(resTex.keys).toEqual(["adams2020", "brown2022", "zhao2025"]);
    expect(resTex.text).toBe("adams2020, brown2022, zhao2025");

    const bib = "@article{zeta2024, title={Z}}\n@book{alpha2020, title={A}}";
    const resBib = extractUniqueCiteKeys(EditorState.create({ doc: bib }))!;
    expect(resBib.keys).toEqual(["alpha2020", "zeta2024"]);
  });

  it("normalizes BibTeX month fields to standard three-letter macros", () => {
    const doc = [
      "@article{a2024,",
      "  title = {One},",
      "  month = {January}",
      "}",
      "",
      "@inproceedings{b2024,",
      "  title = {Two},",
      '  month = "Sept."',
      "}",
      "",
      "@misc{c2024,",
      "  title = {Three},",
      "  month = {03}",
      "}",
    ].join("\n");

    const s1 = EditorState.create({ doc });
    const res = normalizeBibtexMonths(s1)!;
    expect(res.updated).toBe(3);
    const s2 = s1.update(res.spec).state;
    expect(s2.doc.toString()).toContain("month = jan");
    expect(s2.doc.toString()).toContain("month = sep");
    expect(s2.doc.toString()).toContain("month = mar");
    expect(normalizeBibtexMonths(s2)).toBeNull();
  });

  it("strips redundant url fields only from entries that already have a doi", () => {
    const doc = [
      "@article{withdoi2024,",
      "  title = {Has DOI},",
      "  doi   = {10.1234/abc},",
      "  url   = {https://example.com/abc}",
      "}",
      "",
      "@misc{nodoi2024,",
      "  title = {Web Only},",
      "  url   = {https://example.com/web}",
      "}",
    ].join("\n");

    const s1 = EditorState.create({ doc });
    const res = stripBibtexUrlWhenDoi(s1)!;
    expect(res.removed).toBe(1);
    const s2 = s1.update(res.spec).state;
    expect(s2.doc.toString()).not.toContain("https://example.com/abc");
    expect(s2.doc.toString()).toContain("https://example.com/web");
    expect(stripBibtexUrlWhenDoi(s2)).toBeNull();
  });
});
