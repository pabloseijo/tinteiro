import type { EditorState, TransactionSpec } from "@codemirror/state";

interface BibField {
  name: string;
  value: string;
}

interface ParsedEntry {
  type: string;
  key: string;
  fields: BibField[];
  raw: string;
}

function findMatchingDelim(text: string, openIndex: number, openChar: string, closeChar: string) {
  let depth = 0;
  let inQuotes = false;
  for (let i = openIndex; i < text.length; i++) {
    const ch = text[i]!;
    if (ch === "\\" && i + 1 < text.length) {
      i++;
      continue;
    }
    if (ch === '"' && depth === 1) {
      inQuotes = !inQuotes;
      continue;
    }
    if (!inQuotes) {
      if (ch === openChar) depth++;
      else if (ch === closeChar) {
        depth--;
        if (depth === 0) return i;
      }
    }
  }
  return -1;
}

function parseFields(body: string): BibField[] {
  const fields: BibField[] = [];
  let i = 0;
  while (i < body.length) {
    while (i < body.length && /[\s,]/.test(body[i]!)) i++;
    if (i >= body.length) break;

    const nameStart = i;
    while (i < body.length && /[a-zA-Z0-9_:-]/.test(body[i]!)) i++;
    const name = body.slice(nameStart, i).trim().toLowerCase();
    while (i < body.length && /\s/.test(body[i]!)) i++;
    if (!name || body[i] !== "=") break;
    i++; // skip '='
    while (i < body.length && /\s/.test(body[i]!)) i++;

    const valStart = i;
    let depth = 0;
    let inQuotes = false;
    while (i < body.length) {
      const ch = body[i]!;
      if (ch === "\\" && i + 1 < body.length) {
        i += 2;
        continue;
      }
      if (ch === '"' && depth === 0) {
        inQuotes = !inQuotes;
      } else if (!inQuotes) {
        if (ch === "{") depth++;
        else if (ch === "}") depth = Math.max(0, depth - 1);
        else if (ch === "," && depth === 0) break;
      }
      i++;
    }
    const value = body.slice(valStart, i).trim().replace(/\s+/g, " ");
    if (value) fields.push({ name, value });
    if (body[i] === ",") i++;
  }
  return fields;
}

function formatEntry(entry: ParsedEntry): string {
  if (!entry.fields.length) return `@${entry.type}{${entry.key}}`;
  const maxName = entry.fields.reduce((max, f) => Math.max(max, f.name.length), 0);
  const lines = entry.fields.map(
    (field, idx) =>
      `  ${field.name.padEnd(maxName)} = ${field.value}${idx < entry.fields.length - 1 ? "," : ""}`,
  );
  return `@${entry.type}{${entry.key},\n${lines.join("\n")}\n}`;
}

/** Formats BibTeX entries with 2-space aligned fields and sorts them alphabetically by key. */
export function formatBibtexText(source: string): string | null {
  const specials: string[] = [];
  const entries: ParsedEntry[] = [];
  let cursor = 0;

  while (cursor < source.length) {
    const at = source.indexOf("@", cursor);
    if (at < 0) break;
    const typeMatch = /^@([a-zA-Z]+)\s*([{(])/.exec(source.slice(at));
    if (!typeMatch) {
      cursor = at + 1;
      continue;
    }
    const type = typeMatch[1]!.toLowerCase();
    const openChar = typeMatch[2]!;
    const closeChar = openChar === "{" ? "}" : ")";
    const openIndex = at + typeMatch[0].length - 1;
    const closeIndex = findMatchingDelim(source, openIndex, openChar, closeChar);
    if (closeIndex < 0) break;

    const raw = source.slice(at, closeIndex + 1).trim();
    cursor = closeIndex + 1;

    if (type === "comment" || type === "preamble" || type === "string") {
      specials.push(raw);
      continue;
    }

    const inner = source.slice(openIndex + 1, closeIndex);
    const comma = inner.indexOf(",");
    const key = (comma >= 0 ? inner.slice(0, comma) : inner).trim();
    if (!key) continue;
    const fields = comma >= 0 ? parseFields(inner.slice(comma + 1)) : [];
    entries.push({ type, key, fields, raw });
  }

  if (entries.length === 0) return null;

  entries.sort((a, b) => a.key.localeCompare(b.key, undefined, { sensitivity: "base" }));
  const blocks = [...specials, ...entries.map(formatEntry)];
  const formatted = `${blocks.join("\n\n")}\n`;
  return formatted === source ? null : formatted;
}

/** CodeMirror transaction builder that formats and sorts the active BibTeX document. */
export function formatAndSortBibtex(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const source = state.doc.toString();
  const formatted = formatBibtexText(source);
  if (formatted === null) return null;
  return {
    changes: { from: 0, to: state.doc.length, insert: formatted },
    userEvent: "input",
  };
}

/**
 * Removes duplicate BibTeX entries sharing the same citation key (case-insensitive),
 * keeping the richer entry (more fields; ties keep the first occurrence).
 */
export function deduplicateBibtexEntries(
  state: EditorState,
): { spec: TransactionSpec; removed: number } | null {
  if (state.readOnly) return null;
  const source = state.doc.toString();
  const specials: string[] = [];
  const byKey = new Map<string, ParsedEntry>();
  const order: string[] = [];
  let removed = 0;
  let cursor = 0;

  while (cursor < source.length) {
    const at = source.indexOf("@", cursor);
    if (at < 0) break;
    const typeMatch = /^@([a-zA-Z]+)\s*([{(])/.exec(source.slice(at));
    if (!typeMatch) {
      cursor = at + 1;
      continue;
    }
    const type = typeMatch[1]!.toLowerCase();
    const openChar = typeMatch[2]!;
    const closeChar = openChar === "{" ? "}" : ")";
    const openIndex = at + typeMatch[0].length - 1;
    const closeIndex = findMatchingDelim(source, openIndex, openChar, closeChar);
    if (closeIndex < 0) break;

    const raw = source.slice(at, closeIndex + 1).trim();
    cursor = closeIndex + 1;

    if (type === "comment" || type === "preamble" || type === "string") {
      specials.push(raw);
      continue;
    }

    const inner = source.slice(openIndex + 1, closeIndex);
    const comma = inner.indexOf(",");
    const key = (comma >= 0 ? inner.slice(0, comma) : inner).trim();
    if (!key) continue;
    const fields = comma >= 0 ? parseFields(inner.slice(comma + 1)) : [];
    const norm = key.toLowerCase();
    const existing = byKey.get(norm);
    if (existing) {
      removed++;
      if (fields.length > existing.fields.length) {
        byKey.set(norm, { type, key, fields, raw });
      }
    } else {
      byKey.set(norm, { type, key, fields, raw });
      order.push(norm);
    }
  }

  if (removed === 0) return null;
  const blocks = [...specials, ...order.map((k) => formatEntry(byKey.get(k)!))];
  const next = `${blocks.join("\n\n")}\n`;
  return {
    spec: {
      changes: { from: 0, to: state.doc.length, insert: next },
      userEvent: "delete",
    },
    removed,
  };
}

const CITE_CMD_RE =
  /\\(?:cite|citep|citet|parencite|textcite|autocite|footcite|nocite|citeauthor|citeyear)\*?(?:\[[^\]]*\]){0,2}\{([^{}]+)\}/g;

function sortKeysArg(rawArg: string): string {
  const seen = new Set<string>();
  const unique: string[] = [];
  for (const part of rawArg.split(",")) {
    const key = part.trim();
    if (!key) continue;
    const norm = key.toLowerCase();
    if (seen.has(norm)) continue;
    seen.add(norm);
    unique.push(key);
  }
  unique.sort((a, b) => a.localeCompare(b, undefined, { sensitivity: "base" }));
  return unique.join(", ");
}

/**
 * Sorts and deduplicates comma-separated citation keys inside `\cite{...}` commands
 * in the active selection, under the cursor, or across the whole document if empty.
 */
export function sortCitationKeys(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  const doc = state.doc.toString();

  const changes: Array<{ from: number; to: number; insert: string }> = [];

  if (!sel.empty) {
    const slice = doc.slice(sel.from, sel.to);
    CITE_CMD_RE.lastIndex = 0;
    let match: RegExpExecArray | null;
    while ((match = CITE_CMD_RE.exec(slice)) !== null) {
      const arg = match[1]!;
      const sorted = sortKeysArg(arg);
      if (sorted !== arg) {
        const argOffset = match[0].lastIndexOf("{") + 1;
        const from = sel.from + match.index + argOffset;
        changes.push({ from, to: from + arg.length, insert: sorted });
      }
    }
  } else {
    // Check if cursor is inside a specific \cite{...} first; otherwise sort all in doc.
    CITE_CMD_RE.lastIndex = 0;
    const allMatches: Array<{
      from: number;
      to: number;
      arg: string;
      cmdFrom: number;
      cmdTo: number;
    }> = [];
    let match: RegExpExecArray | null;
    while ((match = CITE_CMD_RE.exec(doc)) !== null) {
      const arg = match[1]!;
      const argOffset = match[0].lastIndexOf("{") + 1;
      const from = match.index + argOffset;
      allMatches.push({
        from,
        to: from + arg.length,
        arg,
        cmdFrom: match.index,
        cmdTo: match.index + match[0].length,
      });
    }
    const underCursor = allMatches.find((m) => m.cmdFrom <= sel.head && sel.head <= m.cmdTo);
    const targets = underCursor ? [underCursor] : allMatches;
    for (const target of targets) {
      const sorted = sortKeysArg(target.arg);
      if (sorted !== target.arg) {
        changes.push({ from: target.from, to: target.to, insert: sorted });
      }
    }
  }

  if (changes.length === 0) return null;
  return {
    changes,
    userEvent: "input",
  };
}

const NOISY_BIBTEX_FIELDS = new Set([
  "abstract",
  "annote",
  "date-added",
  "date-modified",
  "file",
  "isbn",
  "issn",
  "keywords",
  "mendeley-groups",
  "mendeley-tags",
  "urldate",
]);

function parseBibtexBlocks(source: string): { specials: string[]; entries: ParsedEntry[] } {
  const specials: string[] = [];
  const entries: ParsedEntry[] = [];
  let cursor = 0;

  while (cursor < source.length) {
    const at = source.indexOf("@", cursor);
    if (at < 0) break;
    const typeMatch = /^@([a-zA-Z]+)\s*([{(])/.exec(source.slice(at));
    if (!typeMatch) {
      cursor = at + 1;
      continue;
    }
    const type = typeMatch[1]!.toLowerCase();
    const openChar = typeMatch[2]!;
    const closeChar = openChar === "{" ? "}" : ")";
    const openIndex = at + typeMatch[0].length - 1;
    const closeIndex = findMatchingDelim(source, openIndex, openChar, closeChar);
    if (closeIndex < 0) break;

    const raw = source.slice(at, closeIndex + 1).trim();
    cursor = closeIndex + 1;

    if (type === "comment" || type === "preamble" || type === "string") {
      specials.push(raw);
      continue;
    }

    const inner = source.slice(openIndex + 1, closeIndex);
    const comma = inner.indexOf(",");
    const key = (comma >= 0 ? inner.slice(0, comma) : inner).trim();
    if (!key) continue;
    const fields = comma >= 0 ? parseFields(inner.slice(comma + 1)) : [];
    entries.push({ type, key, fields, raw });
  }

  return { specials, entries };
}

/**
 * Strips noisy export fields (`abstract`, `file`, `keywords`, `mendeley-*`, `bdsk-*`,
 * `urldate`, `annote`, `issn`, `isbn`, `date-added`, `date-modified`) from all BibTeX entries.
 */
export function stripNoisyBibtexFields(
  state: EditorState,
): { spec: TransactionSpec; removed: number } | null {
  if (state.readOnly) return null;
  const { specials, entries } = parseBibtexBlocks(state.doc.toString());
  if (entries.length === 0) return null;

  let removed = 0;
  const cleaned = entries.map((entry) => {
    const kept = entry.fields.filter((f) => {
      const name = f.name.toLowerCase();
      if (NOISY_BIBTEX_FIELDS.has(name) || name.startsWith("bdsk-")) {
        removed++;
        return false;
      }
      return true;
    });
    return { ...entry, fields: kept };
  });

  if (removed === 0) return null;
  const blocks = [...specials, ...cleaned.map(formatEntry)];
  const next = `${blocks.join("\n\n")}\n`;
  return {
    spec: {
      changes: { from: 0, to: state.doc.length, insert: next },
      userEvent: "delete",
    },
    removed,
  };
}

/**
 * Normalizes `doi` fields across BibTeX entries by stripping `https://doi.org/`,
 * `http://dx.doi.org/`, or `doi:` prefixes.
 */
export function normalizeBibtexDoi(
  state: EditorState,
): { spec: TransactionSpec; updated: number } | null {
  if (state.readOnly) return null;
  const { specials, entries } = parseBibtexBlocks(state.doc.toString());
  if (entries.length === 0) return null;

  let updated = 0;
  const normalized = entries.map((entry) => ({
    ...entry,
    fields: entry.fields.map((f) => {
      if (f.name.toLowerCase() !== "doi") return f;
      const nextValue = f.value.replace(
        /^([{"]?)\s*(?:https?:\/\/(?:dx\.)?doi\.org\/|doi:\s*)/i,
        "$1",
      );
      if (nextValue !== f.value) {
        updated++;
        return { ...f, value: nextValue };
      }
      return f;
    }),
  }));

  if (updated === 0) return null;
  const blocks = [...specials, ...normalized.map(formatEntry)];
  const next = `${blocks.join("\n\n")}\n`;
  return {
    spec: {
      changes: { from: 0, to: state.doc.length, insert: next },
      userEvent: "input",
    },
    updated,
  };
}

function protectAcronymsInTitleValue(rawValue: string): { value: string; count: number } {
  const open = rawValue[0];
  const close = rawValue[rawValue.length - 1];
  if (!((open === "{" && close === "}") || (open === '"' && close === '"'))) {
    return { value: rawValue, count: 0 };
  }
  const inner = rawValue.slice(1, -1);
  let out = "";
  let depth = 0;
  let i = 0;
  let count = 0;

  while (i < inner.length) {
    const ch = inner[i]!;
    if (ch === "\\" && i + 1 < inner.length) {
      let j = i + 1;
      if (/[a-zA-Z@]/.test(inner[j]!)) {
        while (j < inner.length && /[a-zA-Z@]/.test(inner[j]!)) j++;
      } else {
        j++;
      }
      out += inner.slice(i, j);
      i = j;
      continue;
    }
    if (ch === "{") {
      depth++;
      out += ch;
      i++;
      continue;
    }
    if (ch === "}" && depth > 0) {
      depth--;
      out += ch;
      i++;
      continue;
    }
    if (depth === 0 && /[A-Za-z]/.test(ch)) {
      let j = i;
      while (j < inner.length && /[A-Za-z0-9]/.test(inner[j]!)) j++;
      const word = inner.slice(i, j);
      if (/[A-Z].*[A-Z]/.test(word) || /[a-z][A-Z]/.test(word)) {
        out += `{${word}}`;
        count++;
      } else {
        out += word;
      }
      i = j;
      continue;
    }
    out += ch;
    i++;
  }

  return { value: `${open}${out}${close}`, count };
}

/**
 * Protects uppercase acronyms and CamelCase terms (e.g. `LLM`, `GPU`, `LaTeX`, `PyTorch`)
 * inside BibTeX `title` and `booktitle` fields by wrapping unprotected words in `{…}`.
 */
export function protectBibtexAcronyms(
  state: EditorState,
): { spec: TransactionSpec; updated: number } | null {
  if (state.readOnly) return null;
  const { specials, entries } = parseBibtexBlocks(state.doc.toString());
  if (entries.length === 0) return null;

  let updated = 0;
  const nextEntries = entries.map((entry) => ({
    ...entry,
    fields: entry.fields.map((f) => {
      const name = f.name.toLowerCase();
      if (name !== "title" && name !== "booktitle") return f;
      const res = protectAcronymsInTitleValue(f.value);
      if (res.count > 0) {
        updated += res.count;
        return { ...f, value: res.value };
      }
      return f;
    }),
  }));

  if (updated === 0) return null;
  const blocks = [...specials, ...nextEntries.map(formatEntry)];
  const next = `${blocks.join("\n\n")}\n`;
  return {
    spec: {
      changes: { from: 0, to: state.doc.length, insert: next },
      userEvent: "input",
    },
    updated,
  };
}

/**
 * Normalizes `pages` ranges across BibTeX entries to double-hyphen en-dashes (`10-20` or `10–20` → `10--20`).
 */
export function normalizeBibtexPages(
  state: EditorState,
): { spec: TransactionSpec; updated: number } | null {
  if (state.readOnly) return null;
  const { specials, entries } = parseBibtexBlocks(state.doc.toString());
  if (entries.length === 0) return null;

  let updated = 0;
  const nextEntries = entries.map((entry) => ({
    ...entry,
    fields: entry.fields.map((f) => {
      if (f.name.toLowerCase() !== "pages") return f;
      const nextValue = f.value.replace(/(?<!-)(\d+)\s*(?:–|—|-(?!-))\s*(\d+)(?!-)/g, "$1--$2");
      if (nextValue !== f.value) {
        updated++;
        return { ...f, value: nextValue };
      }
      return f;
    }),
  }));

  if (updated === 0) return null;
  const blocks = [...specials, ...nextEntries.map(formatEntry)];
  const next = `${blocks.join("\n\n")}\n`;
  return {
    spec: {
      changes: { from: 0, to: state.doc.length, insert: next },
      userEvent: "input",
    },
    updated,
  };
}

/**
 * Extracts all unique citation keys referenced in `\cite*` commands (skipping `%` comments),
 * or all BibTeX entry keys when invoked on a `.bib` buffer, sorted alphabetically.
 */
export function extractUniqueCiteKeys(state: EditorState): { keys: string[]; text: string } | null {
  const doc = state.doc.toString();
  const seen = new Map<string, string>();

  // First try extracting keys from \cite* commands in uncommented lines.
  const uncommented = doc
    .split("\n")
    .map((line) => {
      for (let i = 0; i < line.length; i++) {
        if (line[i] === "\\") {
          i++;
          continue;
        }
        if (line[i] === "%") return line.slice(0, i);
      }
      return line;
    })
    .join("\n");

  CITE_CMD_RE.lastIndex = 0;
  let match: RegExpExecArray | null;
  while ((match = CITE_CMD_RE.exec(uncommented)) !== null) {
    for (const part of match[1]!.split(",")) {
      const key = part.trim();
      if (key && !seen.has(key.toLowerCase())) {
        seen.set(key.toLowerCase(), key);
      }
    }
  }

  // Fallback for .bib files: extract all @entry{key, ...} keys.
  if (seen.size === 0) {
    const { entries } = parseBibtexBlocks(doc);
    for (const entry of entries) {
      if (!seen.has(entry.key.toLowerCase())) {
        seen.set(entry.key.toLowerCase(), entry.key);
      }
    }
  }

  if (seen.size === 0) return null;
  const keys = [...seen.values()].sort((a, b) =>
    a.localeCompare(b, undefined, { numeric: true, sensitivity: "base" }),
  );
  return { keys, text: keys.join(", ") };
}

const BIBTEX_MONTH_MAP: Record<string, string> = {
  "1": "jan",
  "01": "jan",
  jan: "jan",
  january: "jan",
  "2": "feb",
  "02": "feb",
  feb: "feb",
  february: "feb",
  "3": "mar",
  "03": "mar",
  mar: "mar",
  march: "mar",
  "4": "apr",
  "04": "apr",
  apr: "apr",
  april: "apr",
  "5": "may",
  "05": "may",
  may: "may",
  "6": "jun",
  "06": "jun",
  jun: "jun",
  june: "jun",
  "7": "jul",
  "07": "jul",
  jul: "jul",
  july: "jul",
  "8": "aug",
  "08": "aug",
  aug: "aug",
  august: "aug",
  "9": "sep",
  "09": "sep",
  sep: "sep",
  sept: "sep",
  september: "sep",
  "10": "oct",
  oct: "oct",
  october: "oct",
  "11": "nov",
  nov: "nov",
  november: "nov",
  "12": "dec",
  dec: "dec",
  december: "dec",
};

/**
 * Normalizes BibTeX `month` fields (`{January}`, `"Feb."`, `{03}`, etc.)
 * to standard unbraced three-letter BibTeX macros (`jan`..`dec`).
 */
export function normalizeBibtexMonths(
  state: EditorState,
): { spec: TransactionSpec; updated: number } | null {
  if (state.readOnly) return null;
  const { specials, entries } = parseBibtexBlocks(state.doc.toString());
  if (entries.length === 0) return null;

  let updated = 0;
  const nextEntries = entries.map((entry) => ({
    ...entry,
    fields: entry.fields.map((f) => {
      if (f.name.toLowerCase() !== "month") return f;
      const unwrapped = f.value
        .trim()
        .replace(/^\{([\s\S]*)\}$/, "$1")
        .replace(/^"([\s\S]*)"$/, "$1")
        .trim()
        .replace(/\.$/, "")
        .toLowerCase();
      const macro = BIBTEX_MONTH_MAP[unwrapped];
      if (macro && f.value.trim() !== macro) {
        updated++;
        return { ...f, value: macro };
      }
      return f;
    }),
  }));

  if (updated === 0) return null;
  const blocks = [...specials, ...nextEntries.map(formatEntry)];
  const next = `${blocks.join("\n\n")}\n`;
  return {
    spec: {
      changes: { from: 0, to: state.doc.length, insert: next },
      userEvent: "input",
    },
    updated,
  };
}

/**
 * Strips redundant `url` fields from BibTeX entries that already specify a non-empty `doi` field.
 */
export function stripBibtexUrlWhenDoi(
  state: EditorState,
): { spec: TransactionSpec; removed: number } | null {
  if (state.readOnly) return null;
  const { specials, entries } = parseBibtexBlocks(state.doc.toString());
  if (entries.length === 0) return null;

  let removed = 0;
  const nextEntries = entries.map((entry) => {
    const hasDoi = entry.fields.some((f) => {
      if (f.name.toLowerCase() !== "doi") return false;
      const inner = f.value
        .trim()
        .replace(/^\{([\s\S]*)\}$/, "$1")
        .replace(/^"([\s\S]*)"$/, "$1")
        .trim();
      return inner.length > 0;
    });
    if (!hasDoi) return entry;
    const kept = entry.fields.filter((f) => {
      if (f.name.toLowerCase() === "url") {
        removed++;
        return false;
      }
      return true;
    });
    return { ...entry, fields: kept };
  });

  if (removed === 0) return null;
  const blocks = [...specials, ...nextEntries.map(formatEntry)];
  const next = `${blocks.join("\n\n")}\n`;
  return {
    spec: {
      changes: { from: 0, to: state.doc.length, insert: next },
      userEvent: "input",
    },
    removed,
  };
}
