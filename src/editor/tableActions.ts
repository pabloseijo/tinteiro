import type { EditorState, TransactionSpec } from "@codemirror/state";

const TABLE_ENVS = new Set([
  "tabular",
  "tabular*",
  "tabularx",
  "tabulary",
  "longtable",
  "array",
  "matrix",
  "pmatrix",
  "bmatrix",
  "Bmatrix",
  "vmatrix",
  "Vmatrix",
]);

const HAS_COLSPEC_ENVS = new Set([
  "tabular",
  "tabular*",
  "tabularx",
  "tabulary",
  "longtable",
  "array",
]);

const HAS_WIDTH_ARG_ENVS = new Set(["tabular*", "tabularx", "tabulary"]);

interface TableEnvSpan {
  name: string;
  openFrom: number;
  openTo: number;
  closeFrom: number;
  closeTo: number;
}

function findEnclosingTableEnv(doc: string, pos: number): TableEnvSpan | null {
  const re = /\\(begin|end)\{([^{}]+)\}/g;
  const stack: Array<{ name: string; from: number; to: number }> = [];
  let best: TableEnvSpan | null = null;

  let match: RegExpExecArray | null;
  while ((match = re.exec(doc)) !== null) {
    const kind = match[1];
    const name = match[2]!;
    const from = match.index;
    const to = from + match[0].length;
    if (kind === "begin") {
      stack.push({ name, from, to });
    } else {
      for (let i = stack.length - 1; i >= 0; i--) {
        if (stack[i]!.name === name) {
          const open = stack.splice(i, 1)[0]!;
          if (TABLE_ENVS.has(name) && open.from <= pos && pos <= to) {
            if (!best || open.from > best.openFrom) {
              best = {
                name,
                openFrom: open.from,
                openTo: open.to,
                closeFrom: from,
                closeTo: to,
              };
            }
          }
          break;
        }
      }
    }
  }
  return best;
}

function readBalancedGroup(
  text: string,
  start: number,
  openChar: string,
  closeChar: string,
): { from: number; to: number } | null {
  let i = start;
  while (i < text.length && (text[i] === " " || text[i] === "\t")) i++;
  if (text[i] !== openChar) return null;
  const from = i;
  let depth = 0;
  for (; i < text.length; i++) {
    if (text[i] === "\\" && i + 1 < text.length) {
      i++;
      continue;
    }
    if (text[i] === openChar) depth++;
    else if (text[i] === closeChar) {
      depth--;
      if (depth === 0) return { from, to: i + 1 };
    }
  }
  return null;
}

function findColSpecRange(doc: string, env: TableEnvSpan): { from: number; to: number } | null {
  if (!HAS_COLSPEC_ENVS.has(env.name)) return null;
  let cursor = env.openTo;
  // Skip optional width arg for tabular*, tabularx, tabulary.
  if (HAS_WIDTH_ARG_ENVS.has(env.name)) {
    const widthArg = readBalancedGroup(doc, cursor, "{", "}");
    if (!widthArg) return null;
    cursor = widthArg.to;
  }
  // Skip optional positioning [t]/[b]/[c].
  const opt = readBalancedGroup(doc, cursor, "[", "]");
  if (opt) cursor = opt.to;
  return readBalancedGroup(doc, cursor, "{", "}");
}

interface ColSpecToken {
  text: string;
  isColumn: boolean;
}

function tokenizeColSpec(inner: string): ColSpecToken[] {
  const tokens: ColSpecToken[] = [];
  let i = 0;
  while (i < inner.length) {
    const ch = inner[i]!;
    if (/\s/.test(ch)) {
      i++;
      continue;
    }
    if (ch === "|") {
      tokens.push({ text: "|", isColumn: false });
      i++;
      continue;
    }
    if (ch === "@" || ch === "!" || ch === ">" || ch === "<") {
      const grp = readBalancedGroup(inner, i + 1, "{", "}");
      if (grp) {
        tokens.push({ text: inner.slice(i, grp.to), isColumn: false });
        i = grp.to;
      } else {
        tokens.push({ text: ch, isColumn: false });
        i++;
      }
      continue;
    }
    if (ch === "p" || ch === "m" || ch === "b") {
      const grp = readBalancedGroup(inner, i + 1, "{", "}");
      if (grp) {
        tokens.push({ text: inner.slice(i, grp.to), isColumn: true });
        i = grp.to;
        continue;
      }
    }
    if (/[lcrXCS]/.test(ch)) {
      tokens.push({ text: ch, isColumn: true });
      i++;
      continue;
    }
    tokens.push({ text: ch, isColumn: false });
    i++;
  }
  return tokens;
}

function updateColSpec(inner: string, colIdx: number, mode: "insert" | "delete"): string | null {
  const tokens = tokenizeColSpec(inner);
  const colPositions: number[] = [];
  tokens.forEach((tok, idx) => {
    if (tok.isColumn) colPositions.push(idx);
  });
  if (colPositions.length === 0) return null;

  if (mode === "delete") {
    if (colPositions.length <= 1) return null;
    const clamped = Math.min(colIdx, colPositions.length - 1);
    const removeAt = colPositions[clamped]!;
    tokens.splice(removeAt, 1);
    return tokens.map((t) => t.text).join("");
  }

  const clamped = Math.min(colIdx, colPositions.length - 1);
  const afterAt = colPositions[clamped]!;
  const template = tokens[afterAt]?.text;
  const inserted = template && /^[lcrX]$/.test(template) ? template : "l";
  tokens.splice(afterAt + 1, 0, { text: inserted, isColumn: true });
  return tokens.map((t) => t.text).join("");
}

function findUnescapedAmpersands(code: string): number[] {
  const positions: number[] = [];
  for (let i = 0; i < code.length; i++) {
    if (code[i] === "\\") {
      i++;
      continue;
    }
    if (code[i] === "&") {
      positions.push(i);
    }
  }
  return positions;
}

function splitRowLine(line: string): {
  indent: string;
  cells: string[];
  rowBreak: string;
  comment: string;
} | null {
  if (/\\multicolumn\b/.test(line)) return null;

  const commentMatch = /(^|[^\\])%/.exec(line);
  const codeEnd = commentMatch ? commentMatch.index + commentMatch[1]!.length : line.length;
  const code = line.slice(0, codeEnd);
  const comment = line.slice(codeEnd);

  const amps = findUnescapedAmpersands(code);
  if (amps.length === 0) return null;

  const indent = /^(\s*)/.exec(code)?.[1] ?? "";
  const breakMatch = /(\\\\(?:(?:\[[^\]]*\])|\*)?)\s*$/.exec(code);
  const bodyEnd = breakMatch ? breakMatch.index : code.length;
  const rowBreak = breakMatch ? breakMatch[1]! : "";
  const body = code.slice(indent.length, bodyEnd);

  const bodyAmps = findUnescapedAmpersands(body);
  const cells: string[] = [];
  let start = 0;
  for (const pos of bodyAmps) {
    cells.push(body.slice(start, pos).trim());
    start = pos + 1;
  }
  cells.push(body.slice(start).trim());

  return { indent, cells, rowBreak, comment };
}

function formatRowLine(indent: string, cells: string[], rowBreak: string, comment: string): string {
  const joined = cells.join(" & ");
  const withBreak = rowBreak ? `${joined} ${rowBreak}` : joined;
  const trailing = comment ? ` ${comment.trimStart()}` : "";
  return `${indent}${withBreak}${trailing}`;
}

function mutateTableColumn(state: EditorState, mode: "insert" | "delete"): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const docText = state.doc.toString();
  const env = findEnclosingTableEnv(docText, pos);
  if (!env) return null;

  const curLine = state.doc.lineAt(pos);
  const prefixOnLine = curLine.text.slice(0, pos - curLine.from);
  const colIdx = findUnescapedAmpersands(prefixOnLine).length;

  const openLineNum = state.doc.lineAt(env.openFrom).number;
  const closeLineNum = state.doc.lineAt(env.closeFrom).number;
  if (closeLineNum - openLineNum < 2) return null;

  const changes: Array<{ from: number; to: number; insert: string }> = [];

  // Update column specification if applicable.
  const colSpec = findColSpecRange(docText, env);
  if (colSpec) {
    const inner = docText.slice(colSpec.from + 1, colSpec.to - 1);
    const updated = updateColSpec(inner, colIdx, mode);
    if (updated === null) return null;
    changes.push({ from: colSpec.from + 1, to: colSpec.to - 1, insert: updated });
  }

  let mutatedRows = 0;
  for (let n = openLineNum + 1; n < closeLineNum; n++) {
    const line = state.doc.line(n);
    const parsed = splitRowLine(line.text);
    if (!parsed) continue;
    if (mode === "delete") {
      if (parsed.cells.length <= 1) return null;
      const removeAt = Math.min(colIdx, parsed.cells.length - 1);
      parsed.cells.splice(removeAt, 1);
    } else {
      const insertAt = Math.min(colIdx + 1, parsed.cells.length);
      parsed.cells.splice(insertAt, 0, "");
    }
    const nextLine = formatRowLine(parsed.indent, parsed.cells, parsed.rowBreak, parsed.comment);
    if (nextLine !== line.text) {
      changes.push({ from: line.from, to: line.to, insert: nextLine });
      mutatedRows++;
    }
  }

  if (mutatedRows === 0) return null;
  return {
    changes,
    userEvent: mode === "delete" ? "delete" : "input",
  };
}

/**
 * Inserts a new column immediately after the cursor's column across the enclosing
 * LaTeX table (`tabular`, `tabularx`, `longtable`, `array`, `pmatrix`, etc.).
 */
export function insertLatexTableColumn(state: EditorState): TransactionSpec | null {
  return mutateTableColumn(state, "insert");
}

/**
 * Deletes the column under the cursor across the enclosing LaTeX table.
 * Refuses to delete when only a single column remains.
 */
export function deleteLatexTableColumn(state: EditorState): TransactionSpec | null {
  return mutateTableColumn(state, "delete");
}

function detectDelimiter(headerLine: string): string {
  const tabs = (headerLine.match(/\t/g) ?? []).length;
  if (tabs > 0) return "\t";
  const commas = (headerLine.match(/,/g) ?? []).length;
  const semis = (headerLine.match(/;/g) ?? []).length;
  if (semis > commas) return ";";
  return ",";
}

function parseDelimitedRow(line: string, delimiter: string): string[] {
  const cells: string[] = [];
  let current = "";
  let inQuotes = false;
  for (let i = 0; i < line.length; i++) {
    const ch = line[i]!;
    if (inQuotes) {
      if (ch === '"') {
        if (line[i + 1] === '"') {
          current += '"';
          i++;
        } else {
          inQuotes = false;
        }
      } else {
        current += ch;
      }
    } else if (ch === '"' && current.trim().length === 0) {
      inQuotes = true;
    } else if (ch === delimiter) {
      cells.push(current.trim());
      current = "";
    } else {
      current += ch;
    }
  }
  cells.push(current.trim());
  return cells;
}

function escapeLatexCell(cell: string): string {
  // Keep inline math untouched while escaping %, &, _, # in plain text segments.
  const parts = cell.split(/((?<!\\)\$[^$\n]+\$)/g);
  return parts
    .map((part, idx) => (idx % 2 === 1 ? part : part.replace(/(?<!\\)([%&_#])/g, "\\$1")))
    .join("");
}

function isNumericCell(cell: string): boolean {
  const trimmed = cell.trim();
  if (!trimmed) return false;
  return /^[+-]?\d[\d.,]*(?:\s*(?:%|±\s*\d[\d.,]*))?$/.test(trimmed);
}

/**
 * Converts CSV or TSV lines into a column-aligned `booktabs` LaTeX `tabular` environment,
 * inferring right alignment (`r`) for numeric columns and left alignment (`l`) for text.
 */
export function csvToLatexTableText(input: string, indent = ""): string | null {
  const rawLines = input
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter((line) => line.length > 0);
  if (rawLines.length < 2) return null;

  const delimiter = detectDelimiter(rawLines[0]!);
  const rows = rawLines.map((line) => parseDelimitedRow(line, delimiter));
  const colCount = Math.max(...rows.map((r) => r.length));
  if (colCount < 2) return null;

  const normalized = rows.map((row) => {
    const padded = [...row];
    while (padded.length < colCount) padded.push("");
    return padded.map(escapeLatexCell);
  });

  // Infer alignment from data rows (row 1..N-1).
  const alignments: string[] = [];
  for (let c = 0; c < colCount; c++) {
    const dataCells = normalized
      .slice(1)
      .map((r) => r[c]!)
      .filter((v) => v.length > 0);
    const allNumeric =
      dataCells.length > 0 && dataCells.every((v) => isNumericCell(v.replace(/\\%/g, "%")));
    alignments.push(allNumeric ? "r" : "l");
  }

  // Compute column widths for clean alignment.
  const widths = Array.from({ length: colCount }, (_, c) =>
    Math.max(...normalized.map((r) => r[c]!.length)),
  );

  const formatRow = (row: string[]) => {
    const padded = row.map((cell, c) => (c < colCount - 1 ? cell.padEnd(widths[c]!) : cell));
    return `${indent}  ${padded.join(" & ")} \\\\`;
  };

  const out: string[] = [
    `${indent}\\begin{tabular}{${alignments.join("")}}`,
    `${indent}  \\toprule`,
    formatRow(normalized[0]!),
    `${indent}  \\midrule`,
    ...normalized.slice(1).map(formatRow),
    `${indent}  \\bottomrule`,
    `${indent}\\end{tabular}`,
  ];
  return out.join("\n");
}

/**
 * Converts the selected CSV/TSV block into a formatted LaTeX `tabular` environment.
 */
export function convertCsvToLatexTable(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  if (sel.empty) return null;

  const startLine = state.doc.lineAt(sel.from).number;
  const endPos = state.doc.lineAt(sel.to).from === sel.to ? sel.to - 1 : sel.to;
  const endLine = state.doc.lineAt(endPos).number;

  const from = state.doc.line(startLine).from;
  const to = state.doc.line(endLine).to;
  const original = state.doc.sliceString(from, to);
  const indent = /^([ \t]*)/.exec(state.doc.line(startLine).text)?.[1] ?? "";

  const table = csvToLatexTableText(original, indent);
  if (!table) return null;

  return {
    changes: { from, to, insert: table },
    selection: { anchor: from, head: from + table.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

/**
 * Duplicates the current LaTeX table row immediately below it, preserving indentation
 * and trailing `\\`, and places the cursor at the start of the new row.
 */
export function duplicateLatexTableRow(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const env = findEnclosingTableEnv(state.doc.toString(), pos);
  if (!env) return null;

  const line = state.doc.lineAt(pos);
  const parsed = splitRowLine(line.text);
  if (!parsed) return null;

  const insert = `\n${line.text}`;
  const nextCursor = line.to + 1 + parsed.indent.length;
  return {
    changes: { from: line.to, to: line.to, insert },
    selection: { anchor: nextCursor },
    scrollIntoView: true,
    userEvent: "input",
  };
}

/**
 * Transposes rows and columns of the enclosing LaTeX table environment,
 * updating the column specification and preserving booktabs rules.
 */
export function transposeLatexTable(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const docText = state.doc.toString();
  const env = findEnclosingTableEnv(docText, pos);
  if (!env) return null;

  const openLineNum = state.doc.lineAt(env.openFrom).number;
  const closeLineNum = state.doc.lineAt(env.closeFrom).number;
  if (closeLineNum - openLineNum < 2) return null;

  const dataRows: string[][] = [];
  let rowIndent = "  ";
  let hasBooktabs = false;
  let hasMidrule = false;

  for (let n = openLineNum + 1; n < closeLineNum; n++) {
    const text = state.doc.line(n).text;
    if (/\\toprule\b|\\bottomrule\b/.test(text)) hasBooktabs = true;
    if (/\\midrule\b/.test(text)) hasMidrule = true;
    const parsed = splitRowLine(text);
    if (!parsed) continue;
    if (dataRows.length === 0) rowIndent = parsed.indent;
    dataRows.push(parsed.cells);
  }

  if (dataRows.length < 2) return null;
  const oldCols = Math.max(...dataRows.map((r) => r.length));
  if (oldCols < 2) return null;

  const oldRows = dataRows.length;
  const transposed: string[][] = Array.from({ length: oldCols }, (_, c) =>
    Array.from({ length: oldRows }, (__, r) => dataRows[r]![c] ?? ""),
  );

  const widths = Array.from({ length: oldRows }, (_, c) =>
    Math.max(...transposed.map((r) => r[c]!.length)),
  );

  const formatRow = (row: string[]) => {
    const padded = row.map((cell, c) => (c < oldRows - 1 ? cell.padEnd(widths[c]!) : cell));
    return `${rowIndent}${padded.join(" & ")} \\\\`;
  };

  const bodyLines: string[] = [];
  if (hasBooktabs) bodyLines.push(`${rowIndent}\\toprule`);
  bodyLines.push(formatRow(transposed[0]!));
  if (hasMidrule) bodyLines.push(`${rowIndent}\\midrule`);
  for (let i = 1; i < transposed.length; i++) {
    bodyLines.push(formatRow(transposed[i]!));
  }
  if (hasBooktabs) bodyLines.push(`${rowIndent}\\bottomrule`);

  const changes: Array<{ from: number; to: number; insert: string }> = [];
  const colSpec = findColSpecRange(docText, env);
  if (colSpec) {
    const newSpec = "l".repeat(oldRows);
    changes.push({ from: colSpec.from + 1, to: colSpec.to - 1, insert: newSpec });
  }

  const bodyFrom = state.doc.line(openLineNum + 1).from;
  const bodyTo = state.doc.line(closeLineNum - 1).to;
  changes.push({ from: bodyFrom, to: bodyTo, insert: bodyLines.join("\n") });

  return {
    changes,
    userEvent: "input",
  };
}

function parseTableSortNumber(cell: string): number | null {
  const cleaned = cell
    .replace(/\\(?:textbf|textit|emph|num)\{([^{}]*)\}/g, "$1")
    .replace(/[$%\s\\,]/g, "")
    .trim();
  if (!cleaned || !/^[+-]?\d+(?:\.\d+)?$/.test(cleaned)) return null;
  const num = Number(cleaned);
  return Number.isFinite(num) ? num : null;
}

/**
 * Sorts data rows of the enclosing LaTeX table by the column under the cursor
 * (numerically when all cells in that column are numeric, otherwise naturally
 * alphabetically). Preserves any header row above `\midrule`/`\hline`, and toggles
 * between ascending and descending order when invoked repeatedly.
 */
export function sortLatexTableByColumn(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const docText = state.doc.toString();
  const env = findEnclosingTableEnv(docText, pos);
  if (!env) return null;

  const curLine = state.doc.lineAt(pos);
  const prefixOnLine = curLine.text.slice(0, pos - curLine.from);
  const colIdx = findUnescapedAmpersands(prefixOnLine).length;

  const openLineNum = state.doc.lineAt(env.openFrom).number;
  const closeLineNum = state.doc.lineAt(env.closeFrom).number;
  if (closeLineNum - openLineNum < 3) return null;

  // Find header separator (\midrule or \hline after the first data row).
  let seenFirstDataRow = false;
  let sortStartLine = openLineNum + 1;
  for (let n = openLineNum + 1; n < closeLineNum; n++) {
    const text = state.doc.line(n).text;
    if (seenFirstDataRow && /\\(?:midrule|hline)\b/.test(text)) {
      sortStartLine = n + 1;
      break;
    }
    if (splitRowLine(text)) seenFirstDataRow = true;
  }

  const rows: Array<{ lineNum: number; text: string; key: string }> = [];
  for (let n = sortStartLine; n < closeLineNum; n++) {
    const text = state.doc.line(n).text;
    const parsed = splitRowLine(text);
    if (!parsed) continue;
    rows.push({ lineNum: n, text, key: (parsed.cells[colIdx] ?? "").trim() });
  }
  if (rows.length < 2) return null;

  const nums = rows.map((r) => parseTableSortNumber(r.key));
  const allNumeric = nums.every((v) => v !== null);

  const cmpAsc = (a: (typeof rows)[number], b: (typeof rows)[number]) => {
    if (allNumeric) {
      return parseTableSortNumber(a.key)! - parseTableSortNumber(b.key)!;
    }
    return a.key.localeCompare(b.key, undefined, { numeric: true, sensitivity: "base" });
  };

  const asc = [...rows].sort(cmpAsc);
  const alreadyAsc = asc.every((r, i) => r.text === rows[i]!.text);
  const sorted = alreadyAsc ? [...asc].reverse() : asc;
  if (sorted.every((r, i) => r.text === rows[i]!.text)) return null;

  const changes = rows.map((orig, i) => {
    const line = state.doc.line(orig.lineNum);
    return { from: line.from, to: line.to, insert: sorted[i]!.text };
  });

  return {
    changes,
    userEvent: "input",
  };
}

function unescapeLatexCellForCsv(cell: string): string {
  return cell
    .replace(/\\([%&_#$])/g, "$1")
    .replace(/\\textasciitilde\{\}/g, "~")
    .replace(/\\textasciicircum\{\}/g, "^")
    .trim();
}

function formatCsvField(value: string): string {
  if (/[",\r\n]/.test(value)) {
    return `"${value.replace(/"/g, '""')}"`;
  }
  return value;
}

/**
 * Extracts all data rows from the enclosing LaTeX table at the cursor as RFC 4180 CSV.
 */
export function latexTableToCsv(state: EditorState): { csv: string; rows: number } | null {
  const pos = state.selection.main.head;
  const docText = state.doc.toString();
  const env = findEnclosingTableEnv(docText, pos);
  if (!env) return null;

  const openLineNum = state.doc.lineAt(env.openFrom).number;
  const closeLineNum = state.doc.lineAt(env.closeFrom).number;
  const csvLines: string[] = [];

  for (let n = openLineNum + 1; n < closeLineNum; n++) {
    const parsed = splitRowLine(state.doc.line(n).text);
    if (!parsed) continue;
    csvLines.push(parsed.cells.map((c) => formatCsvField(unescapeLatexCellForCsv(c))).join(","));
  }

  if (csvLines.length === 0) return null;
  return { csv: csvLines.join("\n"), rows: csvLines.length };
}

/**
 * Upgrades a classic `\hline` + vertical-bar (`|l|c|r|`) LaTeX table into a clean
 * `booktabs` table (`\toprule`, `\midrule`, `\bottomrule`, without vertical rules).
 */
export function upgradeTableToBooktabs(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const docText = state.doc.toString();
  const env = findEnclosingTableEnv(docText, pos);
  if (!env) return null;

  const openLineNum = state.doc.lineAt(env.openFrom).number;
  const closeLineNum = state.doc.lineAt(env.closeFrom).number;
  if (closeLineNum - openLineNum < 2) return null;

  const changes: Array<{ from: number; to: number; insert: string }> = [];

  // Strip vertical rules `|` from column specification.
  const colSpec = findColSpecRange(docText, env);
  if (colSpec) {
    const inner = docText.slice(colSpec.from + 1, colSpec.to - 1);
    const stripped = inner.replace(/\|/g, "");
    if (stripped && stripped !== inner) {
      changes.push({ from: colSpec.from + 1, to: colSpec.to - 1, insert: stripped });
    }
  }

  // Locate first and last data rows so we know which \hline is top, mid, or bottom.
  let firstDataLine = -1;
  let lastDataLine = -1;
  for (let n = openLineNum + 1; n < closeLineNum; n++) {
    if (splitRowLine(state.doc.line(n).text)) {
      if (firstDataLine === -1) firstDataLine = n;
      lastDataLine = n;
    }
  }

  for (let n = openLineNum + 1; n < closeLineNum; n++) {
    const line = state.doc.line(n);
    const hlineOnly = /^([ \t]*)(?:\\hline\s*)+$/.exec(line.text);
    if (!hlineOnly) continue;
    const indent = hlineOnly[1] ?? "";
    let replacement: string;
    if (firstDataLine !== -1 && n < firstDataLine) {
      replacement = `${indent}\\toprule`;
    } else if (lastDataLine !== -1 && n > lastDataLine) {
      replacement = `${indent}\\bottomrule`;
    } else {
      replacement = `${indent}\\midrule`;
    }
    if (replacement !== line.text) {
      changes.push({ from: line.from, to: line.to, insert: replacement });
    }
  }

  if (changes.length === 0) return null;
  return {
    changes,
    userEvent: "input",
  };
}

/**
 * Exports all data rows of the enclosing LaTeX table at the cursor as a GitHub-Flavored
 * Markdown table, preserving column alignments (`l`, `c`, `r`) from the column spec.
 */
export function latexTableToMarkdown(
  state: EditorState,
): { markdown: string; rows: number } | null {
  const pos = state.selection.main.head;
  const docText = state.doc.toString();
  const env = findEnclosingTableEnv(docText, pos);
  if (!env) return null;

  const openLineNum = state.doc.lineAt(env.openFrom).number;
  const closeLineNum = state.doc.lineAt(env.closeFrom).number;
  const dataRows: string[][] = [];

  for (let n = openLineNum + 1; n < closeLineNum; n++) {
    const parsed = splitRowLine(state.doc.line(n).text);
    if (!parsed) continue;
    dataRows.push(parsed.cells.map((c) => unescapeLatexCellForCsv(c).replace(/\|/g, "\\|")));
  }

  if (dataRows.length === 0) return null;
  const numCols = Math.max(...dataRows.map((r) => r.length));
  if (numCols === 0) return null;

  const colSpec = findColSpecRange(docText, env);
  const specCols = colSpec
    ? tokenizeColSpec(docText.slice(colSpec.from + 1, colSpec.to - 1))
        .filter((tok) => tok.isColumn)
        .map((tok) => tok.text)
    : [];

  const alignments = Array.from({ length: numCols }, (_, c) => {
    const spec = specCols[c] ?? "l";
    if (spec === "c") return ":---:";
    if (spec === "r" || spec === "S") return "---:";
    return "---";
  });

  const formatRow = (cells: string[]) =>
    `| ${Array.from({ length: numCols }, (_, c) => cells[c] ?? "").join(" | ")} |`;

  const lines: string[] = [formatRow(dataRows[0]!), `| ${alignments.join(" | ")} |`];
  for (let i = 1; i < dataRows.length; i++) {
    lines.push(formatRow(dataRows[i]!));
  }

  return { markdown: lines.join("\n"), rows: dataRows.length };
}

const COL_ALIGN_CYCLE: Record<string, string> = {
  l: "c",
  c: "r",
  r: "l",
};

/**
 * Cycles the alignment of the current column (`l` → `c` → `r` → `l`) in the
 * enclosing LaTeX table's column specification.
 */
export function cycleTableColumnAlignment(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const docText = state.doc.toString();
  const env = findEnclosingTableEnv(docText, pos);
  if (!env) return null;

  const colSpec = findColSpecRange(docText, env);
  if (!colSpec) return null;

  const curLine = state.doc.lineAt(pos);
  const prefixOnLine = curLine.text.slice(0, pos - curLine.from);
  const colIdx = findUnescapedAmpersands(prefixOnLine).length;

  const inner = docText.slice(colSpec.from + 1, colSpec.to - 1);
  const tokens = tokenizeColSpec(inner);
  const colPositions: number[] = [];
  tokens.forEach((tok, idx) => {
    if (tok.isColumn) colPositions.push(idx);
  });
  if (colIdx >= colPositions.length) return null;

  const tokIdx = colPositions[colIdx]!;
  const current = tokens[tokIdx]!.text;
  const next = COL_ALIGN_CYCLE[current];
  if (!next) return null;

  tokens[tokIdx] = { text: next, isColumn: true };
  const updated = tokens.map((t) => t.text).join("");
  if (updated === inner) return null;

  return {
    changes: { from: colSpec.from + 1, to: colSpec.to - 1, insert: updated },
    userEvent: "input",
  };
}

/**
 * Moves the current column of the enclosing LaTeX table one position left (`direction = -1`)
 * or right (`direction = 1`) across all data rows and updates the column specification.
 */
export function moveLatexTableColumn(
  state: EditorState,
  direction: -1 | 1,
): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const docText = state.doc.toString();
  const env = findEnclosingTableEnv(docText, pos);
  if (!env) return null;

  const curLine = state.doc.lineAt(pos);
  const prefixOnLine = curLine.text.slice(0, pos - curLine.from);
  const colIdx = findUnescapedAmpersands(prefixOnLine).length;
  const targetIdx = colIdx + direction;
  if (targetIdx < 0) return null;

  const openLineNum = state.doc.lineAt(env.openFrom).number;
  const closeLineNum = state.doc.lineAt(env.closeFrom).number;
  const maxIdx = Math.max(colIdx, targetIdx);

  const rowChanges: Array<{ from: number; to: number; insert: string }> = [];
  for (let n = openLineNum + 1; n < closeLineNum; n++) {
    const line = state.doc.line(n);
    const parsed = splitRowLine(line.text);
    if (!parsed || maxIdx >= parsed.cells.length) continue;
    const nextCells = [...parsed.cells];
    const tmp = nextCells[colIdx]!;
    nextCells[colIdx] = nextCells[targetIdx]!;
    nextCells[targetIdx] = tmp;
    const suffix = parsed.rowBreak ? ` ${parsed.rowBreak}` : "";
    const insert = `${parsed.indent}${nextCells.join(" & ")}${suffix}${parsed.comment}`;
    if (insert !== line.text) {
      rowChanges.push({ from: line.from, to: line.to, insert });
    }
  }

  if (rowChanges.length === 0) return null;

  const changes: Array<{ from: number; to: number; insert: string }> = [];
  const colSpec = findColSpecRange(docText, env);
  if (colSpec) {
    const inner = docText.slice(colSpec.from + 1, colSpec.to - 1);
    const tokens = tokenizeColSpec(inner);
    const colPositions: number[] = [];
    tokens.forEach((tok, idx) => {
      if (tok.isColumn) colPositions.push(idx);
    });
    if (maxIdx < colPositions.length) {
      const iA = colPositions[colIdx]!;
      const iB = colPositions[targetIdx]!;
      const tmpTok = tokens[iA]!;
      tokens[iA] = tokens[iB]!;
      tokens[iB] = tmpTok;
      const nextSpec = tokens.map((t) => t.text).join("");
      if (nextSpec !== inner) {
        changes.push({ from: colSpec.from + 1, to: colSpec.to - 1, insert: nextSpec });
      }
    }
  }

  changes.push(...rowChanges);
  return {
    changes,
    userEvent: "input",
  };
}

/**
 * Moves the current data row of the enclosing LaTeX table one row up (`direction = -1`)
 * or down (`direction = 1`), stopping at horizontal rules (`\toprule`, `\midrule`, `\hline`,
 * `\bottomrule`) and preserving the cursor column on the moved row.
 */
export function moveLatexTableRow(state: EditorState, direction: -1 | 1): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const docText = state.doc.toString();
  const env = findEnclosingTableEnv(docText, pos);
  if (!env) return null;

  const openLineNum = state.doc.lineAt(env.openFrom).number;
  const closeLineNum = state.doc.lineAt(env.closeFrom).number;
  const curLine = state.doc.lineAt(pos);
  if (curLine.number <= openLineNum || curLine.number >= closeLineNum) return null;
  if (!splitRowLine(curLine.text)) return null;

  const targetNum = curLine.number + direction;
  if (targetNum <= openLineNum || targetNum >= closeLineNum) return null;
  const targetLine = state.doc.line(targetNum);
  if (!splitRowLine(targetLine.text)) return null;

  const col = pos - curLine.from;
  const first = direction === -1 ? targetLine : curLine;
  const second = direction === -1 ? curLine : targetLine;
  const swapped = `${second.text}\n${first.text}`;
  const nextLineStart = direction === -1 ? first.from : first.from + second.text.length + 1;

  return {
    changes: { from: first.from, to: second.to, insert: swapped },
    selection: { anchor: nextLineStart + Math.min(col, curLine.text.length) },
    scrollIntoView: true,
    userEvent: "input",
  };
}

const TEXTBF_WRAP_RE = /^\\textbf\{([\s\S]*)\}$/;

/**
 * Toggles `\textbf{…}` on all non-empty cells of the first data row (header row)
 * of the enclosing LaTeX table.
 */
export function toggleTableHeaderBold(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const docText = state.doc.toString();
  const env = findEnclosingTableEnv(docText, pos);
  if (!env) return null;

  const openLineNum = state.doc.lineAt(env.openFrom).number;
  const closeLineNum = state.doc.lineAt(env.closeFrom).number;
  for (let n = openLineNum + 1; n < closeLineNum; n++) {
    const line = state.doc.line(n);
    const parsed = splitRowLine(line.text);
    if (!parsed) continue;
    const nonEmpty = parsed.cells.filter((c) => c.trim().length > 0);
    if (nonEmpty.length === 0) return null;

    const allBold = nonEmpty.every((c) => TEXTBF_WRAP_RE.test(c.trim()));
    const nextCells = parsed.cells.map((cell) => {
      const trimmed = cell.trim();
      if (!trimmed) return cell;
      if (allBold) {
        return trimmed.replace(TEXTBF_WRAP_RE, "$1");
      }
      return TEXTBF_WRAP_RE.test(trimmed) ? trimmed : `\\textbf{${trimmed}}`;
    });

    const suffix = parsed.rowBreak ? ` ${parsed.rowBreak}` : "";
    const insert = `${parsed.indent}${nextCells.join(" & ")}${suffix}${parsed.comment}`;
    if (insert === line.text) return null;
    return {
      changes: { from: line.from, to: line.to, insert },
      scrollIntoView: true,
      userEvent: "input",
    };
  }
  return null;
}

/**
 * Inserts a `\midrule` (or `\hline` when the enclosing table uses `\hline` instead
 * of `booktabs`) directly below the current table row, matching its indentation.
 */
export function insertTableRuleBelow(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const docText = state.doc.toString();
  const env = findEnclosingTableEnv(docText, pos);
  if (!env) return null;

  const openLineNum = state.doc.lineAt(env.openFrom).number;
  const closeLineNum = state.doc.lineAt(env.closeFrom).number;
  const curLine = state.doc.lineAt(pos);
  if (curLine.number <= openLineNum || curLine.number >= closeLineNum) return null;

  const envBody = docText.slice(env.openFrom, env.closeFrom);
  const usesBooktabs =
    /\\(?:toprule|midrule|bottomrule)\b/.test(envBody) || !/\\hline\b/.test(envBody);
  const rule = usesBooktabs ? "\\midrule" : "\\hline";
  const indent = /^([ \t]*)/.exec(curLine.text)?.[1] ?? "  ";
  const insert = `\n${indent}${rule}`;

  return {
    changes: { from: curLine.to, to: curLine.to, insert },
    selection: { anchor: curLine.to + insert.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

/**
 * Clears the contents of the table cell under the cursor while preserving
 * column separators (`&`), row break (`\\`), and indentation.
 */
export function clearLatexTableCell(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const docText = state.doc.toString();
  const env = findEnclosingTableEnv(docText, pos);
  if (!env) return null;

  const openLineNum = state.doc.lineAt(env.openFrom).number;
  const closeLineNum = state.doc.lineAt(env.closeFrom).number;
  const curLine = state.doc.lineAt(pos);
  if (curLine.number <= openLineNum || curLine.number >= closeLineNum) return null;

  const parsed = splitRowLine(curLine.text);
  if (!parsed) return null;

  const commentMatch = /(^|[^\\])%/.exec(curLine.text);
  const codeEnd = commentMatch ? commentMatch.index + commentMatch[1]!.length : curLine.text.length;
  const code = curLine.text.slice(0, codeEnd);
  const amps = findUnescapedAmpersands(code);
  const rel = pos - curLine.from;
  let colIdx = 0;
  for (const ampPos of amps) {
    if (ampPos < rel) colIdx++;
  }
  if (colIdx >= parsed.cells.length) colIdx = parsed.cells.length - 1;
  if (parsed.cells[colIdx] === "") return null;

  const nextCells = parsed.cells.slice();
  nextCells[colIdx] = "";
  const insert = formatRowLine(parsed.indent, nextCells, parsed.rowBreak, parsed.comment);
  let cursorOffset = parsed.indent.length;
  for (let i = 0; i < colIdx; i++) {
    cursorOffset += nextCells[i]!.length + 3;
  }

  return {
    changes: { from: curLine.from, to: curLine.to, insert },
    selection: { anchor: curLine.from + cursorOffset },
    scrollIntoView: true,
    userEvent: "input",
  };
}

/**
 * Inserts a new empty row matching the enclosing table's column count directly
 * below the current row, placing the cursor in the first cell.
 */
export function insertEmptyLatexTableRow(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const docText = state.doc.toString();
  const env = findEnclosingTableEnv(docText, pos);
  if (!env) return null;

  const openLineNum = state.doc.lineAt(env.openFrom).number;
  const closeLineNum = state.doc.lineAt(env.closeFrom).number;
  const curLine = state.doc.lineAt(pos);
  if (curLine.number <= openLineNum || curLine.number >= closeLineNum) return null;

  let colCount = splitRowLine(curLine.text)?.cells.length ?? 0;
  if (colCount === 0) {
    for (let n = openLineNum + 1; n < closeLineNum; n++) {
      const parsed = splitRowLine(state.doc.line(n).text);
      if (parsed) {
        colCount = parsed.cells.length;
        break;
      }
    }
  }
  if (colCount === 0) {
    const specRange = findColSpecRange(docText, env);
    if (specRange) {
      const tokens = tokenizeColSpec(docText.slice(specRange.from, specRange.to));
      colCount = tokens.filter((t) => t.isColumn).length;
    }
  }
  if (colCount < 1) return null;

  const indent = /^([ \t]*)/.exec(curLine.text)?.[1] ?? "  ";
  const emptyCells = Array<string>(colCount).fill("");
  const rowText = formatRowLine(indent, emptyCells, "\\\\", "");
  const insert = `\n${rowText}`;

  return {
    changes: { from: curLine.to, to: curLine.to, insert },
    selection: { anchor: curLine.to + 1 + indent.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

/**
 * Deletes the current row inside the enclosing LaTeX table environment.
 */
export function deleteLatexTableRow(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const docText = state.doc.toString();
  const env = findEnclosingTableEnv(docText, pos);
  if (!env) return null;

  const openLineNum = state.doc.lineAt(env.openFrom).number;
  const closeLineNum = state.doc.lineAt(env.closeFrom).number;
  const curLine = state.doc.lineAt(pos);
  if (curLine.number <= openLineNum || curLine.number >= closeLineNum) return null;

  const from = curLine.from;
  const to = curLine.number < state.doc.lines ? curLine.to + 1 : curLine.to;
  return {
    changes: { from, to, insert: "" },
    selection: { anchor: Math.min(from, state.doc.length - (to - from)) },
    scrollIntoView: true,
    userEvent: "delete",
  };
}

/**
 * Toggles the trailing `\\` row break on the current LaTeX table data row
 * while preserving indentation and any trailing `%` comment.
 */
export function toggleTableRowBreak(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const docText = state.doc.toString();
  const env = findEnclosingTableEnv(docText, pos);
  if (!env) return null;

  const openLineNum = state.doc.lineAt(env.openFrom).number;
  const closeLineNum = state.doc.lineAt(env.closeFrom).number;
  const curLine = state.doc.lineAt(pos);
  if (curLine.number <= openLineNum || curLine.number >= closeLineNum) return null;

  const parsed = splitRowLine(curLine.text);
  if (!parsed) return null;

  const nextBreak = parsed.rowBreak ? "" : "\\\\";
  const insert = formatRowLine(parsed.indent, parsed.cells, nextBreak, parsed.comment);
  if (insert === curLine.text) return null;

  return {
    changes: { from: curLine.from, to: curLine.to, insert },
    selection: { anchor: curLine.from + Math.min(pos - curLine.from, insert.length) },
    scrollIntoView: true,
    userEvent: "input",
  };
}
