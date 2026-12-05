import { describe, expect, it } from "vitest";
import type { Locale } from "../i18n/index.svelte";
import { askGuides, tokenize } from "./qa";

const COVERED_CASES: Array<{ locale: Locale; query: string; expectedSlug: string }> = [
  // English (6)
  { locale: "en", query: "How do I cite a source with \\cite?", expectedSlug: "bibliography" },
  { locale: "en", query: "compiler errors and logs", expectedSlug: "compile" },
  { locale: "en", query: "work offline without internet", expectedSlug: "offline" },
  { locale: "en", query: "jump between PDF and source SyncTeX", expectedSlug: "pdf" },
  { locale: "en", query: "prepare an accessible PDF", expectedSlug: "pdf" },
  { locale: "en", query: "spell checking dictionaries", expectedSlug: "writing" },
  // Spanish (6)
  { locale: "es", query: "como citar una fuente con \\cite", expectedSlug: "bibliography" },
  { locale: "es", query: "errores de compilacion", expectedSlug: "compile" },
  { locale: "es", query: "trabajar sin conexion", expectedSlug: "offline" },
  { locale: "es", query: "saltar entre el PDF y el codigo", expectedSlug: "pdf" },
  { locale: "es", query: "elegir el archivo principal del proyecto", expectedSlug: "projects" },
  { locale: "es", query: "correccion ortografica", expectedSlug: "writing" },
  // Galician (6)
  { locale: "gl", query: "como citar unha fonte con \\cite", expectedSlug: "bibliography" },
  { locale: "gl", query: "erros de compilacion", expectedSlug: "compile" },
  { locale: "gl", query: "preparar o proxecto antes de desconectarte", expectedSlug: "offline" },
  { locale: "gl", query: "saltar entre o PDF e o codigo", expectedSlug: "pdf" },
  { locale: "gl", query: "escoller o ficheiro principal", expectedSlug: "projects" },
  { locale: "gl", query: "correccion ortografica", expectedSlug: "writing" },
];

const UNCOVERED_CASES: Array<{ locale: Locale; query: string }> = [
  // English (3)
  { locale: "en", query: "how much does a monthly subscription invoice cost" },
  { locale: "en", query: "connect kubernetes cluster docker registry" },
  { locale: "en", query: "export spreadsheet to microsoft excel xlsx" },
  // Spanish (3)
  { locale: "es", query: "cuanto cuesta la suscripcion mensual con tarjeta" },
  { locale: "es", query: "ejecutar cuadernos jupyter python en la nube" },
  { locale: "es", query: "factura fiscal impuesto IVA empresa" },
  // Galician (3)
  { locale: "gl", query: "canto custa a subscricion mensual con tarxeta" },
  { locale: "gl", query: "despregar contedores kubernetes na nube" },
  { locale: "gl", query: "exportar follas de calculo microsoft excel" },
];

describe("offline documentation Q&A (BM25)", () => {
  it("preserves LaTeX commands and folds accents in tokenization", () => {
    expect(tokenize("Compilación con \\includegraphics", "es")).toEqual([
      "compilacion",
      "\\includegraphics",
      "includegraphics",
    ]);
  });

  it("retrieves accurate top citations for 18 covered queries across en, es, and gl", () => {
    for (const tc of COVERED_CASES) {
      const res = askGuides(tc.query, tc.locale);
      expect(res.covered, `expected covered for [${tc.locale}] "${tc.query}"`).toBe(true);
      expect(res.hits.length).toBeGreaterThan(0);
      const slugs = res.hits.map((h) => h.section.slug);
      expect(slugs, `query [${tc.locale}] "${tc.query}" got ${slugs.join(",")}`).toContain(
        tc.expectedSlug,
      );
    }
  });

  it("abstains on 100% of out-of-scope queries across en, es, and gl", () => {
    for (const tc of UNCOVERED_CASES) {
      const res = askGuides(tc.query, tc.locale);
      expect(res.covered, `expected abstention for [${tc.locale}] "${tc.query}"`).toBe(false);
      expect(res.hits).toHaveLength(0);
    }
  });
});
