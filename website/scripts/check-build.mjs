import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const locales = [
  { language: "en", path: "", heading: "Compiler errors" },
  { language: "es", path: "es/", heading: "Errores de compilación" },
  { language: "gl", path: "gl/", heading: "Erros de compilación" },
];

for (const { language, path, heading } of locales) {
  const root = new URL(`../build/${path}`, import.meta.url);
  const home = await readFile(new URL("index.html", root), "utf8");
  assert(home.includes(`<html lang="${language}"`), `Missing ${language} entry point`);

  const page = await readFile(new URL("compile/index.html", root), "utf8");
  assert(page.includes('id="compiler-errors"'), `Missing ${language} compiler errors anchor`);

  const search = JSON.parse(await readFile(new URL("search-index.json", root), "utf8"));
  const entry = search
    .flatMap((group) => group.documents)
    .find(
      (doc) =>
        doc.t === heading && doc.u === `/tinteiro/${path}compile/` && doc.h === "#compiler-errors",
    );
  assert(entry, `Missing ${language} compiler errors in the search index`);
}

console.log("Verified the entry point, compiler errors heading and search index in all languages.");
