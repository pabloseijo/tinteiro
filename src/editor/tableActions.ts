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
