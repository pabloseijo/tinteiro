import type { EditorState, TransactionSpec } from "@codemirror/state";

const UNICODE_TO_LATEX: Record<string, string> = {
  á: "\\'{a}",
  é: "\\'{e}",
  í: "\\'{\\i}",
  ó: "\\'{o}",
  ú: "\\'{u}",
  ý: "\\'{y}",
  Á: "\\'{A}",
  É: "\\'{E}",
  Í: "\\'{I}",
  Ó: "\\'{O}",
  Ú: "\\'{U}",
  Ý: "\\'{Y}",
  à: "\\`{a}",
  è: "\\`{e}",
  ì: "\\`{\\i}",
  ò: "\\`{o}",
  ù: "\\`{u}",
  À: "\\`{A}",
  È: "\\`{E}",
  Ì: "\\`{I}",
  Ò: "\\`{O}",
  Ù: "\\`{U}",
  â: "\\^{a}",
  ê: "\\^{e}",
  î: "\\^{\\i}",
  ô: "\\^{o}",
  û: "\\^{u}",
  Â: "\\^{A}",
  Ê: "\\^{E}",
  Î: "\\^{I}",
  Ô: "\\^{O}",
  Û: "\\^{U}",
  ä: '\\"{a}',
  ë: '\\"{e}',
  ï: '\\"{\\i}',
  ö: '\\"{o}',
  ü: '\\"{u}',
  ÿ: '\\"{y}',
  Ä: '\\"{A}',
  Ë: '\\"{E}',
  Ï: '\\"{I}',
  Ö: '\\"{O}',
  Ü: '\\"{U}',
  ã: "\\~{a}",
  ñ: "\\~{n}",
  õ: "\\~{o}",
  Ã: "\\~{A}",
  Ñ: "\\~{N}",
  Õ: "\\~{O}",
  ç: "\\c{c}",
  Ç: "\\c{C}",
  å: "\\aa{}",
  Å: "\\AA{}",
  ø: "\\o{}",
  Ø: "\\O{}",
  æ: "\\ae{}",
  Æ: "\\AE{}",
  œ: "\\oe{}",
  Œ: "\\OE{}",
  ß: "\\ss{}",
  "¡": "!`",
  "¿": "?`",
  "—": "---",
  "–": "--",
  "…": "\\ldots{}",
};

const ACCENT_MAP: Record<string, Record<string, string>> = {
  "'": {
    a: "á",
    e: "é",
    i: "í",
    "\\i": "í",
    o: "ó",
    u: "ú",
    y: "ý",
    A: "Á",
    E: "É",
    I: "Í",
    O: "Ó",
    U: "Ú",
    Y: "Ý",
  },
  "`": {
    a: "à",
    e: "è",
    i: "ì",
    "\\i": "ì",
    o: "ò",
    u: "ù",
    A: "À",
    E: "È",
    I: "Ì",
    O: "Ò",
    U: "Ù",
  },
  "^": {
    a: "â",
    e: "ê",
    i: "î",
    "\\i": "î",
    o: "ô",
    u: "û",
    A: "Â",
    E: "Ê",
    I: "Î",
    O: "Ô",
    U: "Û",
  },
  '"': {
    a: "ä",
    e: "ë",
    i: "ï",
    "\\i": "ï",
    o: "ö",
    u: "ü",
    y: "ÿ",
    A: "Ä",
    E: "Ë",
    I: "Ï",
    O: "Ö",
    U: "Ü",
  },
  "~": {
    a: "ã",
    n: "ñ",
    o: "õ",
    A: "Ã",
    N: "Ñ",
    O: "Õ",
  },
  c: {
    c: "ç",
    C: "Ç",
  },
};

const SPECIAL_MACRO_TO_UNICODE: Record<string, string> = {
  aa: "å",
  AA: "Å",
  o: "ø",
  O: "Ø",
  ae: "æ",
  AE: "Æ",
  oe: "œ",
  OE: "Œ",
  ss: "ß",
  ldots: "…",
};

/**
 * Converts accented Unicode characters and common typographic punctuation in `text`
 * into portable ASCII LaTeX macros (e.g. `é` → `\'{e}`, `ñ` → `\~{n}`, `—` → `---`).
 */
export function convertUnicodeToLatexText(text: string): string {
  let out = "";
  for (const ch of text) {
    out += UNICODE_TO_LATEX[ch] ?? ch;
  }
  return out;
}

/**
 * Converts LaTeX accent macros and common typographic sequences (e.g. `\'e`, `\'{e}`,
 * `{\'e}`, `\~{n}`, `\c{c}`, `\ss{}`, `!\``, `?\``) into Unicode characters.
 */
export function convertLatexAccentsToUnicodeText(text: string): string {
  // 1. Braced group around accent macro: {\'e}, {\'{e}}, {\~n}, {\c{c}}
  let out = text.replace(
    /\{\\(['`"^~])(?:\{([a-zA-Z]|\\i)\}|([a-zA-Z]|\\i))\}/g,
    (full, acc: string, braced?: string, bare?: string) => {
      const letter = braced ?? bare ?? "";
      return ACCENT_MAP[acc]?.[letter] ?? full;
    },
  );

  // 2. Unwrapped accent macro: \'{e}, \'e, \~{n}, \~n, \'{\i}, \"\i
  out = out.replace(
    /\\(['`"^~])(?:\{([a-zA-Z]|\\i)\}|([a-zA-Z]|\\i))/g,
    (full, acc: string, braced?: string, bare?: string) => {
      const letter = braced ?? bare ?? "";
      return ACCENT_MAP[acc]?.[letter] ?? full;
    },
  );

  // 3. Cedilla: {\c{c}}, \c{c}, \c c
  out = out.replace(/\{\\c\{([cC])\}\}|\\c\{([cC])\}|\\c ([cC])\b/g, (full, a, b, c) => {
    const letter = (a ?? b ?? c ?? "") as string;
    return ACCENT_MAP.c?.[letter] ?? full;
  });

  // 4. Special letter / ellipsis macros: \aa{}, \o{}, \ae{}, \oe{}, \ss{}, \ldots{}
  out = out.replace(
    /\{\\(aa|AA|ae|AE|oe|OE|ss|o|O|ldots)\}|\\(aa|AA|ae|AE|oe|OE|ss|o|O|ldots)\{\}/g,
    (full, a, b) => {
      const name = (a ?? b ?? "") as string;
      return SPECIAL_MACRO_TO_UNICODE[name] ?? full;
    },
  );

  // 5. Spanish inverted punctuation ligatures.
  out = out.replace(/!`/g, "¡").replace(/\?`/g, "¿");

  return out;
}

/**
 * Converts Unicode accents and punctuation to ASCII LaTeX macros in the selection
 * (or the full document when selection is empty).
 */
export function unicodeToLatexAccents(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  const from = sel.empty ? 0 : sel.from;
  const to = sel.empty ? state.doc.length : sel.to;
  const original = state.doc.sliceString(from, to);
  const converted = convertUnicodeToLatexText(original);
  if (converted === original) return null;
  return {
    changes: { from, to, insert: converted },
    selection: sel.empty ? undefined : { anchor: from, head: from + converted.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

/**
 * Converts LaTeX accent macros to Unicode characters in the selection
 * (or the full document when selection is empty).
 */
export function latexAccentsToUnicode(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  const from = sel.empty ? 0 : sel.from;
  const to = sel.empty ? state.doc.length : sel.to;
  const original = state.doc.sliceString(from, to);
  const converted = convertLatexAccentsToUnicodeText(original);
  if (converted === original) return null;
  return {
    changes: { from, to, insert: converted },
    selection: sel.empty ? undefined : { anchor: from, head: from + converted.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}
