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
