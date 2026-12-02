import { describe, expect, it } from "vitest";
import { catalogs, format, pickLocale } from "./index.svelte";

const placeholders = (text: string) => (text.match(/\{\w+\}/g) ?? []).sort();

describe("catalogs", () => {
  const sourceKeys = Object.keys(catalogs.en).sort();

  for (const locale of ["es", "gl"] as const) {
    it(`${locale} has exactly the keys of en, with the same placeholders`, () => {
      const catalog: Record<string, string> = catalogs[locale];
      expect(Object.keys(catalog).sort()).toEqual(sourceKeys);
      for (const key of sourceKeys) {
        const source = (catalogs.en as Record<string, string>)[key] ?? "";
        expect(placeholders(catalog[key] ?? ""), key).toEqual(placeholders(source));
      }
    });
  }

  it("has no empty string", () => {
    for (const catalog of Object.values(catalogs)) {
      for (const [key, text] of Object.entries(catalog)) expect(text.trim(), key).not.toBe("");
    }
  });
});

describe("pickLocale", () => {
  it("prefers the override", () => {
    expect(pickLocale(["es-ES"], "gl")).toBe("gl");
  });

  it("takes the first system language that has a catalog", () => {
    expect(pickLocale(["fr-FR", "gl-ES", "en-US"], null)).toBe("gl");
  });

  it("ignores names that only exist on every object", () => {
    expect(pickLocale(["constructor-US"], "toString")).toBe("en");
  });

  it("falls back to English", () => {
    expect(pickLocale(["fr-FR", "de"], null)).toBe("en");
    expect(pickLocale([], "xx")).toBe("en");
  });
});

describe("format", () => {
  it("fills placeholders and leaves unknown ones visible", () => {
    expect(format("Move “{name}”?", { name: "a.tex" })).toBe("Move “a.tex”?");
    expect(format("{missing}")).toBe("{missing}");
  });
});
