import type { ChangeSpec, EditorState, TransactionSpec } from "@codemirror/state";
import { findMathAt } from "./mathHover";

/** Sorts all lines intersecting the main selection alphabetically (case-insensitive). */
export function sortSelectedLines(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const { from, to } = state.selection.main;
  const startLine = state.doc.lineAt(from);
  const endPos = to > from && state.doc.lineAt(to).from === to ? to - 1 : to;
  const endLine = state.doc.lineAt(endPos);
  if (startLine.number === endLine.number) return null;

  const lines: string[] = [];
  for (let n = startLine.number; n <= endLine.number; n++) {
    lines.push(state.doc.line(n).text);
  }
  const sorted = [...lines].sort((a, b) =>
    a.localeCompare(b, undefined, { sensitivity: "base", numeric: true }),
  );
  if (sorted.every((line, i) => line === lines[i])) return null;

  const insert = sorted.join("\n");
  return {
    changes: { from: startLine.from, to: endLine.to, insert },
    selection: { anchor: startLine.from, head: startLine.from + insert.length },
    userEvent: "input",
  };
}

/** Removes trailing spaces and tabs from every line in the document. */
export function trimTrailingWhitespace(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const changes: ChangeSpec[] = [];
  for (let n = 1; n <= state.doc.lines; n++) {
    const line = state.doc.line(n);
    const match = /[ \t]+$/.exec(line.text);
    if (match) {
      changes.push({ from: line.from + match.index, to: line.to, insert: "" });
    }
  }
  if (!changes.length) return null;
  return { changes, userEvent: "delete" };
}

/** Inserts the current date in ISO `YYYY-MM-DD` format at the main selection. */
export function insertTodayDate(state: EditorState, now = new Date()): TransactionSpec | null {
  if (state.readOnly) return null;
  const { from, to } = state.selection.main;
  const year = now.getFullYear();
  const month = String(now.getMonth() + 1).padStart(2, "0");
  const day = String(now.getDate()).padStart(2, "0");
  const insert = `${year}-${month}-${day}`;
  return {
    changes: { from, to, insert },
    selection: { anchor: from + insert.length },
    userEvent: "input",
  };
}

/** Wraps the main selection in `\begin{env}...\end{env}` or inserts an empty environment block. */
export function wrapInEnvironment(state: EditorState, env: string): TransactionSpec | null {
  if (state.readOnly) return null;
  const name = env.trim();
  if (!name) return null;
  const { from, to } = state.selection.main;
  const line = state.doc.lineAt(from);
  const indent = /^(\s*)/.exec(line.text)?.[1] ?? "";
  const open = `\\begin{${name}}`;
  const close = `${indent}\\end{${name}}`;

  if (from === to) {
    const body = `${indent}  `;
    const insert = `${open}\n${body}\n${close}`;
    return {
      changes: { from, to, insert },
      selection: { anchor: from + open.length + 1 + body.length },
      scrollIntoView: true,
      userEvent: "input",
    };
  }

  const selected = state.doc.sliceString(from, to);
  const indented = selected
    .split("\n")
    .map((text) => (text.length ? `${indent}  ${text}` : text))
    .join("\n");
  const insert = `${open}\n${indented}\n${close}`;
  return {
    changes: { from, to, insert },
    selection: { anchor: from + open.length + 1, head: from + open.length + 1 + indented.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

const SECTION_CMD_RE =
  /\\(part|chapter|section|subsection|subsubsection|paragraph|subparagraph)(\*?)\s*(?:\[[^\]]*\])?\s*\{/;
const ENV_TAG_RE = /\\(begin|end)\s*\{([^{}\s]+)\}/g;

interface EnvToken {
  kind: "begin" | "end";
  name: string;
  nameFrom: number;
  nameTo: number;
  from: number;
  to: number;
}

function findEnclosingEnvPair(
  docText: string,
  pos: number,
): { open: EnvToken; close: EnvToken } | null {
  const tokens: EnvToken[] = [];
  ENV_TAG_RE.lastIndex = 0;
  let match: RegExpExecArray | null;
  while ((match = ENV_TAG_RE.exec(docText)) !== null) {
    const braceStart = docText.indexOf("{", match.index);
    const name = match[2]!;
    tokens.push({
      kind: match[1] as "begin" | "end",
      name,
      nameFrom: braceStart + 1,
      nameTo: braceStart + 1 + name.length,
      from: match.index,
      to: match.index + match[0].length,
    });
  }

  const stack: EnvToken[] = [];
  const pairs: Array<{ open: EnvToken; close: EnvToken }> = [];
  for (const token of tokens) {
    if (token.kind === "begin") {
      stack.push(token);
    } else {
      for (let i = stack.length - 1; i >= 0; i--) {
        if (stack[i]!.name === token.name) {
          pairs.push({ open: stack[i]!, close: token });
          stack.splice(i, 1);
          break;
        }
      }
    }
  }

  let innermost: { open: EnvToken; close: EnvToken } | null = null;
  for (const pair of pairs) {
    if (pair.open.from <= pos && pos <= pair.close.to) {
      if (!innermost || pair.close.to - pair.open.from < innermost.close.to - innermost.open.from) {
        innermost = pair;
      }
    }
  }
  return innermost;
}

/**
 * Toggles the `*` (numbered ↔ unnumbered) on a sectioning command on the current line,
 * or on the innermost enclosing `\begin{env}...\end{env}` pair around the cursor.
 */
export function toggleStarAtCursor(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const line = state.doc.lineAt(pos);

  const secMatch = SECTION_CMD_RE.exec(line.text);
  if (secMatch) {
    const cmdEnd = line.from + secMatch.index + 1 + secMatch[1]!.length;
    if (secMatch[2] === "*") {
      return { changes: { from: cmdEnd, to: cmdEnd + 1, insert: "" }, userEvent: "input" };
    }
    return { changes: { from: cmdEnd, to: cmdEnd, insert: "*" }, userEvent: "input" };
  }

  const innermost = findEnclosingEnvPair(state.doc.toString(), pos);
  if (!innermost) return null;
  const starred = innermost.open.name.endsWith("*");
  const nextName = starred ? innermost.open.name.slice(0, -1) : `${innermost.open.name}*`;
  return {
    changes: [
      { from: innermost.open.nameFrom, to: innermost.open.nameTo, insert: nextName },
      { from: innermost.close.nameFrom, to: innermost.close.nameTo, insert: nextName },
    ],
    userEvent: "input",
  };
}

/** Jumps the cursor between matching `\begin{env}` and `\end{env}` boundaries. */
export function jumpToMatchingEnv(state: EditorState): TransactionSpec | null {
  const pos = state.selection.main.head;
  const pair = findEnclosingEnvPair(state.doc.toString(), pos);
  if (!pair) return null;
  const onClose = pos >= pair.close.from && pos <= pair.close.to;
  const target = onClose ? pair.open.from : pair.close.from;
  return {
    selection: { anchor: target },
    scrollIntoView: true,
    userEvent: "select",
  };
}

/**
 * Selects the body of the innermost enclosing `\begin{env}...\end{env}` block.
 * If the body is already selected, expands the selection to include `\begin` and `\end`.
 */
export function selectEnclosingEnv(state: EditorState): TransactionSpec | null {
  const sel = state.selection.main;
  const pair = findEnclosingEnvPair(state.doc.toString(), sel.head);
  if (!pair) return null;
  const bodyFrom = pair.open.to;
  const bodyTo = pair.close.from;
  const alreadyCoversBody = sel.from <= bodyFrom && sel.to >= bodyTo;
  const from = alreadyCoversBody ? pair.open.from : bodyFrom;
  const to = alreadyCoversBody ? pair.close.to : bodyTo;
  if (sel.from === from && sel.to === to) return null;
  return {
    selection: { anchor: from, head: to },
    scrollIntoView: true,
    userEvent: "select",
  };
}

/**
 * Converts straight or curly double quotes (`"..."` / `“...”`) in the selection
 * (or current line if empty) into LaTeX typographic quotes (`` ``...'' ``),
 * leaving escaped `\"` accents untouched.
 */
export function convertToLatexQuotes(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  const range = sel.empty ? state.doc.lineAt(sel.head) : sel;
  const original = state.doc.sliceString(range.from, range.to);

  let next = original.replace(/“([^”\n]*)”/g, "``$1''");
  next = next.replace(/(^|[^\\])"([^"\n\\]*(?:\\.[^"\n\\]*)*)"/g, "$1``$2''");
  if (next === original) return null;

  return {
    changes: { from: range.from, to: range.to, insert: next },
    selection: sel.empty
      ? { anchor: Math.min(sel.head, range.from + next.length) }
      : { anchor: range.from, head: range.from + next.length },
    userEvent: "input",
  };
}

const MINOR_WORDS = new Set([
  "a",
  "an",
  "and",
  "as",
  "at",
  "but",
  "by",
  "de",
  "del",
  "e",
  "el",
  "en",
  "for",
  "in",
  "la",
  "las",
  "los",
  "nor",
  "o",
  "of",
  "on",
  "or",
  "para",
  "per",
  "por",
  "the",
  "to",
  "up",
  "via",
  "y",
]);

/** Transforms the selected text to Title Case while preserving LaTeX commands (`\cmd`). */
export function titleCaseSelection(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const { from, to } = state.selection.main;
  if (from === to) return null;
  const original = state.doc.sliceString(from, to);

  // Split into LaTeX commands (`\foo`) vs plain text chunks so commands are untouched.
  const parts = original.split(/(\\[a-zA-Z@]+\*?)/g);
  const words = original.match(/[a-zA-ZÀ-ÖØ-öø-ÿ]+/g) ?? [];
  let wordIndex = 0;
  const totalWords = words.length;

  const next = parts
    .map((part) => {
      if (part.startsWith("\\")) {
        const cmdWords = part.match(/[a-zA-ZÀ-ÖØ-öø-ÿ]+/g)?.length ?? 0;
        wordIndex += cmdWords;
        return part;
      }
      return part.replace(/[a-zA-ZÀ-ÖØ-öø-ÿ]+/g, (word) => {
        const idx = wordIndex++;
        const lower = word.toLowerCase();
        if (idx > 0 && idx < totalWords - 1 && MINOR_WORDS.has(lower)) {
          return lower;
        }
        return lower.charAt(0).toUpperCase() + lower.slice(1);
      });
    })
    .join("");

  if (next === original) return null;
  return {
    changes: { from, to, insert: next },
    selection: { anchor: from, head: from + next.length },
    userEvent: "input",
  };
}

function splitUnescapedAmpersands(line: string): string[] | null {
  const commentMatch = /(^|[^\\])%/.exec(line);
  const codeEnd = commentMatch ? commentMatch.index + commentMatch[1]!.length : line.length;
  const code = line.slice(0, codeEnd);
  const cells: string[] = [];
  let start = 0;
  for (let i = 0; i < code.length; i++) {
    if (code[i] === "\\") {
      i++;
      continue;
    }
    if (code[i] === "&") {
      cells.push(code.slice(start, i));
      start = i + 1;
    }
  }
  if (cells.length === 0) return null;
  cells.push(line.slice(start));
  return cells;
}

/**
 * Aligns `&` column separators across selected lines, or across the body of the
 * innermost enclosing LaTeX environment (e.g. `tabular`, `align`, `bmatrix`).
 */
export function alignLatexTable(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  let startLineNum: number;
  let endLineNum: number;

  if (!sel.empty) {
    startLineNum = state.doc.lineAt(sel.from).number;
    const endPos = state.doc.lineAt(sel.to).from === sel.to ? sel.to - 1 : sel.to;
    endLineNum = state.doc.lineAt(endPos).number;
  } else {
    const pair = findEnclosingEnvPair(state.doc.toString(), sel.head);
    if (!pair) return null;
    startLineNum = state.doc.lineAt(pair.open.to).number + 1;
    endLineNum = state.doc.lineAt(pair.close.from).number - 1;
  }

  if (startLineNum > endLineNum) return null;

  const parsed: Array<{ indent: string; cells: string[] } | null> = [];
  const widths: number[] = [];
  const rawLines: string[] = [];

  for (let n = startLineNum; n <= endLineNum; n++) {
    const text = state.doc.line(n).text;
    rawLines.push(text);
    const cells = splitUnescapedAmpersands(text);
    if (!cells) {
      parsed.push(null);
      continue;
    }
    const indent = /^(\s*)/.exec(text)?.[1] ?? "";
    const trimmed = cells.map((cell) => cell.trim());
    for (let c = 0; c < trimmed.length - 1; c++) {
      widths[c] = Math.max(widths[c] ?? 0, trimmed[c]!.length);
    }
    parsed.push({ indent, cells: trimmed });
  }

  if (widths.length === 0) return null;

  const formatted = rawLines.map((raw, i) => {
    const row = parsed[i];
    if (!row) return raw;
    const alignedCells = row.cells.map((cell, c) =>
      c < row.cells.length - 1 ? cell.padEnd(widths[c] ?? cell.length) : cell,
    );
    return `${row.indent}${alignedCells.join(" & ")}`;
  });

  if (formatted.every((line, i) => line === rawLines[i])) return null;

  const from = state.doc.line(startLineNum).from;
  const to = state.doc.line(endLineNum).to;
  return {
    changes: { from, to, insert: formatted.join("\n") },
    userEvent: "input",
  };
}

const SECTION_PREFIX: Record<string, string> = {
  part: "part",
  chapter: "ch",
  section: "sec",
  subsection: "subsec",
  subsubsection: "subsec",
  paragraph: "par",
  subparagraph: "par",
};

const ENV_PREFIX: Record<string, string> = {
  figure: "fig",
  subfigure: "fig",
  table: "tab",
  longtable: "tab",
  equation: "eq",
  align: "eq",
  gather: "eq",
  multline: "eq",
  theorem: "thm",
  lemma: "lem",
  corollary: "cor",
  proposition: "prop",
  definition: "def",
  algorithm: "alg",
  lstlisting: "lst",
  minted: "lst",
};

export function slugifyLabel(raw: string): string {
  return raw
    .replace(/\\[a-zA-Z]+\*?/g, " ")
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "")
    .slice(0, 40)
    .replace(/-+$/, "");
}

/**
 * Inserts a context-aware `\label{prefix:slug}` based on the current sectioning command
 * or enclosing LaTeX environment (`figure`, `table`, `equation`, `theorem`, etc.).
 */
export function insertSmartLabel(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  const line = state.doc.lineAt(sel.head);
  const indent = /^(\s*)/.exec(line.text)?.[1] ?? "";

  const sec =
    /\\(part|chapter|section|subsection|subsubsection|paragraph|subparagraph)\*?\s*(?:\[[^\]]*\])?\s*\{([^{}]+)\}/.exec(
      line.text,
    );
  if (sec) {
    const prefix = SECTION_PREFIX[sec[1]!] ?? "sec";
    const slug = slugifyLabel(sec[2]!);
    const label = `\\label{${prefix}:${slug}}`;
    const insert = `\n${indent}${label}`;
    const anchor = slug ? line.to + insert.length : line.to + insert.length - 1;
    return {
      changes: { from: line.to, to: line.to, insert },
      selection: { anchor },
      scrollIntoView: true,
      userEvent: "input",
    };
  }

  const docText = state.doc.toString();
  const pair = findEnclosingEnvPair(docText, sel.head);
  if (pair) {
    const baseEnv = pair.open.name.replace(/\*$/, "");
    const prefix = ENV_PREFIX[baseEnv];
    if (prefix) {
      const body = docText.slice(pair.open.to, pair.close.from);
      const cap = /\\caption\s*(?:\[[^\]]*\])?\s*\{([^{}]+)\}/.exec(body);
      const slug = cap ? slugifyLabel(cap[1]!) : "";
      const insert = `\\label{${prefix}:${slug}}`;
      const anchor = slug ? sel.from + insert.length : sel.from + insert.length - 1;
      return {
        changes: { from: sel.from, to: sel.to, insert },
        selection: { anchor },
        scrollIntoView: true,
        userEvent: "input",
      };
    }
  }

  const insert = "\\label{}";
  return {
    changes: { from: sel.from, to: sel.to, insert },
    selection: { anchor: sel.from + insert.length - 1 },
    scrollIntoView: true,
    userEvent: "input",
  };
}

/**
 * Removes the innermost enclosing `\begin{env}...\end{env}` wrapper around the cursor
 * and outdents its body by up to 2 spaces. Refuses to unwrap `document`.
 */
export function unwrapEnclosingEnv(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const pair = findEnclosingEnvPair(state.doc.toString(), pos);
  if (!pair || pair.open.name === "document") return null;

  const openLine = state.doc.lineAt(pair.open.from);
  const closeLine = state.doc.lineAt(pair.close.from);

  if (openLine.number === closeLine.number) {
    const inner = state.doc.sliceString(pair.open.to, pair.close.from);
    return {
      changes: { from: pair.open.from, to: pair.close.to, insert: inner },
      selection: { anchor: pair.open.from },
      scrollIntoView: true,
      userEvent: "delete",
    };
  }

  const innerLines: string[] = [];
  for (let n = openLine.number + 1; n < closeLine.number; n++) {
    const text = state.doc.line(n).text;
    innerLines.push(text.replace(/^ {1,2}/, ""));
  }
  const insert = innerLines.join("\n");
  return {
    changes: { from: openLine.from, to: closeLine.to, insert },
    selection: { anchor: openLine.from },
    scrollIntoView: true,
    userEvent: "delete",
  };
}

/**
 * Switches the LaTeX math expression under the cursor between inline (`$...$`)
 * and display (`\[ ... \]`) delimiters. Leaves `\begin{...}` math environments unchanged.
 */
export function toggleMathStyle(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const docText = state.doc.toString();
  const hit = findMathAt(docText, pos);
  if (!hit) return null;

  const raw = docText.slice(hit.from, hit.to);
  if (raw.startsWith("\\begin{")) return null;

  if (hit.displayMode) {
    const collapsed = hit.tex.replace(/\s+/g, " ").trim();
    const insert = `$${collapsed}$`;
    return {
      changes: { from: hit.from, to: hit.to, insert },
      selection: { anchor: hit.from + 1, head: hit.from + 1 + collapsed.length },
      scrollIntoView: true,
      userEvent: "input",
    };
  }

  const line = state.doc.lineAt(hit.from);
  const indent = /^(\s*)/.exec(line.text)?.[1] ?? "";
  const insert = `\\[\n${indent}  ${hit.tex}\n${indent}\\]`;
  const bodyStart = hit.from + 3 + indent.length + 2;
  return {
    changes: { from: hit.from, to: hit.to, insert },
    selection: { anchor: bodyStart, head: bodyStart + hit.tex.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

const SECTION_LEVELS = [
  "part",
  "chapter",
  "section",
  "subsection",
  "subsubsection",
  "paragraph",
  "subparagraph",
] as const;

const SECTION_SHIFT_RE =
  /\\(part|chapter|section|subsection|subsubsection|paragraph|subparagraph)(\*?)(?=\s*(?:\[|\{))/g;

/**
 * Promotes (`delta = -1`) or demotes (`delta = 1`) LaTeX sectioning commands
 * (`\part` ↔ `\chapter` ↔ `\section` ↔ `\subsection` ↔ `\subsubsection` ↔ `\paragraph` ↔ `\subparagraph`)
 * on the current line or across all selected lines, preserving `*` and optional `[short]` titles.
 */
export function shiftSectionLevel(state: EditorState, delta: -1 | 1): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  const startLine = state.doc.lineAt(sel.from).number;
  const endPos = !sel.empty && state.doc.lineAt(sel.to).from === sel.to ? sel.to - 1 : sel.to;
  const endLine = state.doc.lineAt(endPos).number;

  const from = state.doc.line(startLine).from;
  const to = state.doc.line(endLine).to;
  const original = state.doc.sliceString(from, to);

  const next = original.replace(SECTION_SHIFT_RE, (full, cmd: string, star: string) => {
    const idx = SECTION_LEVELS.indexOf(cmd as (typeof SECTION_LEVELS)[number]);
    if (idx === -1) return full;
    const targetIdx = idx + delta;
    if (targetIdx < 0 || targetIdx >= SECTION_LEVELS.length) return full;
    return `\\${SECTION_LEVELS[targetIdx]}${star}`;
  });

  if (next === original) return null;
  return {
    changes: { from, to, insert: next },
    userEvent: "input",
  };
}

/**
 * Converts selected lines (or current line) into a LaTeX `itemize` (or `enumerate`) list,
 * stripping leading Markdown/plain bullets or numbers. When the selection is empty and the cursor
 * is already inside an `itemize` or `enumerate` environment, toggles between `itemize` and `enumerate`.
 */
export function convertOrToggleLatexList(
  state: EditorState,
  ordered = false,
): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;

  if (sel.empty) {
    const pair = findEnclosingEnvPair(state.doc.toString(), sel.head);
    if (pair && (pair.open.name === "itemize" || pair.open.name === "enumerate")) {
      const target = pair.open.name === "itemize" ? "enumerate" : "itemize";
      const openText = state.doc.sliceString(pair.open.from, pair.open.to);
      const closeText = state.doc.sliceString(pair.close.from, pair.close.to);
      return {
        changes: [
          {
            from: pair.open.from,
            to: pair.open.to,
            insert: openText.replace(`\\begin{${pair.open.name}}`, `\\begin{${target}}`),
          },
          {
            from: pair.close.from,
            to: pair.close.to,
            insert: closeText.replace(`\\end{${pair.close.name}}`, `\\end{${target}}`),
          },
        ],
        userEvent: "input",
      };
    }
  }

  const startLine = state.doc.lineAt(sel.from).number;
  const endPos = !sel.empty && state.doc.lineAt(sel.to).from === sel.to ? sel.to - 1 : sel.to;
  const endLine = state.doc.lineAt(endPos).number;

  const lines: string[] = [];
  let baseIndent: string | null = null;
  for (let n = startLine; n <= endLine; n++) {
    const text = state.doc.line(n).text;
    if (text.trim().length === 0) continue;
    if (baseIndent === null) {
      baseIndent = /^(\s*)/.exec(text)?.[1] ?? "";
    }
    const cleaned = text
      .trim()
      .replace(/^(?:\\item\b\s*|[-*+•]\s+|\d+[.)]\s+)/, "")
      .trim();
    if (cleaned.length > 0) {
      lines.push(cleaned);
    }
  }

  if (lines.length === 0) return null;
  const indent = baseIndent ?? "";
  const env = ordered ? "enumerate" : "itemize";
  const body = lines.map((item) => `${indent}  \\item ${item}`).join("\n");
  const insert = `${indent}\\begin{${env}}\n${body}\n${indent}\\end{${env}}`;

  const from = state.doc.line(startLine).from;
  const to = state.doc.line(endLine).to;
  return {
    changes: { from, to, insert },
    selection: { anchor: from, head: from + insert.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

const MATH_ENV_CYCLE = ["equation", "align", "gather", "multline"] as const;

/**
 * Cycles the enclosing display math environment through
 * `equation` → `align` → `gather` → `multline` → `equation` (preserving any `*`),
 * or converts a `\[…\]` / `$$…$$` display math block into `\begin{equation}…\end{equation}`.
 */
export function cycleMathEnvironment(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const docText = state.doc.toString();

  const pair = findEnclosingEnvPair(docText, pos);
  if (pair) {
    const starred = pair.open.name.endsWith("*");
    const base = starred ? pair.open.name.slice(0, -1) : pair.open.name;
    const idx = MATH_ENV_CYCLE.indexOf(base as (typeof MATH_ENV_CYCLE)[number]);
    if (idx !== -1) {
      const nextName = `${MATH_ENV_CYCLE[(idx + 1) % MATH_ENV_CYCLE.length]!}${starred ? "*" : ""}`;
      const openText = state.doc.sliceString(pair.open.from, pair.open.to);
      const closeText = state.doc.sliceString(pair.close.from, pair.close.to);
      return {
        changes: [
          {
            from: pair.open.from,
            to: pair.open.to,
            insert: openText.replace(`\\begin{${pair.open.name}}`, `\\begin{${nextName}}`),
          },
          {
            from: pair.close.from,
            to: pair.close.to,
            insert: closeText.replace(`\\end{${pair.close.name}}`, `\\end{${nextName}}`),
          },
        ],
        userEvent: "input",
      };
    }
  }

  const hit = findMathAt(docText, pos);
  if (!hit || !hit.displayMode) return null;
  const raw = docText.slice(hit.from, hit.to);
  if (raw.startsWith("\\begin{")) return null;

  const line = state.doc.lineAt(hit.from);
  const indent = /^(\s*)/.exec(line.text)?.[1] ?? "";
  const body = hit.tex
    .split("\n")
    .map((l) => `${indent}  ${l.trim()}`)
    .join("\n");
  const insert = `\\begin{equation}\n${body}\n${indent}\\end{equation}`;
  return {
    changes: { from: hit.from, to: hit.to, insert },
    userEvent: "input",
  };
}

function stripOuterParens(expr: string): string {
  const trimmed = expr.trim();
  if (!trimmed.startsWith("(") || !trimmed.endsWith(")")) return trimmed;
  let depth = 0;
  for (let i = 0; i < trimmed.length; i++) {
    if (trimmed[i] === "(") depth++;
    else if (trimmed[i] === ")") {
      depth--;
      if (depth === 0 && i < trimmed.length - 1) return trimmed;
    }
  }
  return trimmed.slice(1, -1).trim();
}

function splitTopLevelSlash(expr: string): [string, string] | null {
  let parenDepth = 0;
  let braceDepth = 0;
  let bracketDepth = 0;
  let slashIdx = -1;
  for (let i = 0; i < expr.length; i++) {
    const ch = expr[i]!;
    if (ch === "\\" && i + 1 < expr.length) {
      i++;
      continue;
    }
    if (ch === "(") parenDepth++;
    else if (ch === ")" && parenDepth > 0) parenDepth--;
    else if (ch === "{") braceDepth++;
    else if (ch === "}" && braceDepth > 0) braceDepth--;
    else if (ch === "[") bracketDepth++;
    else if (ch === "]" && bracketDepth > 0) bracketDepth--;
    else if (ch === "/" && parenDepth === 0 && braceDepth === 0 && bracketDepth === 0) {
      slashIdx = i;
      break;
    }
  }
  if (slashIdx <= 0 || slashIdx >= expr.length - 1) return null;
  const num = stripOuterParens(expr.slice(0, slashIdx));
  const den = stripOuterParens(expr.slice(slashIdx + 1));
  if (!num || !den) return null;
  return [num, den];
}

/**
 * Converts a selected `num/den` expression (or the `num/den` token under the cursor)
 * into `\frac{num}{den}`, unwrapping redundant outer parentheses like `(a + b)/(c + d)`.
 */
export function convertSlashToFrac(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  let from = sel.from;
  let to = sel.to;

  if (sel.empty) {
    const line = state.doc.lineAt(sel.head);
    const rel = sel.head - line.from;
    const text = line.text;
    let start = rel;
    while (start > 0 && !/[\s$,;:=<>]/.test(text[start - 1]!)) start--;
    let end = rel;
    while (end < text.length && !/[\s$,;:=<>]/.test(text[end]!)) end++;
    from = line.from + start;
    to = line.from + end;
  }

  const raw = state.doc.sliceString(from, to);
  const parts = splitTopLevelSlash(raw);
  if (!parts) return null;

  const insert = `\\frac{${parts[0]}}{${parts[1]}}`;
  return {
    changes: { from, to, insert },
    selection: { anchor: from, head: from + insert.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

/**
 * Transforms the selected text to UPPERCASE or lowercase while leaving LaTeX
 * commands (`\LaTeX`, `\emph`, etc.) untouched.
 */
export function transformLatexCase(
  state: EditorState,
  mode: "upper" | "lower",
): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  if (sel.empty) return null;

  const original = state.doc.sliceString(sel.from, sel.to);
  const transformed = original
    .split(/(\\[a-zA-Z@]+\*?)/g)
    .map((part, idx) =>
      idx % 2 === 1 ? part : mode === "upper" ? part.toUpperCase() : part.toLowerCase(),
    )
    .join("");

  if (transformed === original) return null;
  return {
    changes: { from: sel.from, to: sel.to, insert: transformed },
    selection: { anchor: sel.from, head: sel.from + transformed.length },
    userEvent: "input",
  };
}

const STRUCTURAL_UNWRAP_SKIP = new Set([
  "begin",
  "end",
  "documentclass",
  "usepackage",
  "input",
  "include",
  "bibliography",
  "bibliographystyle",
  "label",
]);

function findMatchingDelim(doc: string, openIdx: number, openCh: string, closeCh: string): number {
  let depth = 0;
  for (let i = openIdx; i < doc.length; i++) {
    const ch = doc[i]!;
    if (ch === "\\" && i + 1 < doc.length) {
      i++;
      continue;
    }
    if (ch === openCh) depth++;
    else if (ch === closeCh) {
      depth--;
      if (depth === 0) return i;
    }
  }
  return -1;
}

/**
 * Unwraps the innermost enclosing LaTeX command at the cursor (e.g. `\textbf{foo}` → `foo`,
 * `\textcolor{red}{text}` → `text`), preserving nested braces inside the unwrapped body
 * and skipping structural commands like `\begin`, `\end`, `\documentclass`, and `\usepackage`.
 */
export function unwrapLatexCommand(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const doc = state.doc.toString();
  const pos = state.selection.main.head;

  let best: { from: number; to: number; innerStart: number; innerEnd: number } | null = null;
  const n = doc.length;

  for (let i = 0; i < n; i++) {
    if (doc[i] !== "\\") continue;
    // Skip escaped backslashes (\\cmd).
    let bs = 0;
    for (let k = i - 1; k >= 0 && doc[k] === "\\"; k--) bs++;
    if (bs % 2 === 1) continue;

    let j = i + 1;
    while (j < n && /[a-zA-Z@]/.test(doc[j]!)) j++;
    if (j === i + 1) continue;
    if (j < n && doc[j] === "*") j++;

    const baseName = doc.slice(i + 1, j).replace(/\*$/, "");
    if (STRUCTURAL_UNWRAP_SKIP.has(baseName)) {
      i = j - 1;
      continue;
    }

    let k = j;
    // Skip optional [...] arguments.
    while (k < n) {
      while (k < n && (doc[k] === " " || doc[k] === "\t")) k++;
      if (k < n && doc[k] === "[") {
        const closeBracket = findMatchingDelim(doc, k, "[", "]");
        if (closeBracket === -1) break;
        k = closeBracket + 1;
      } else {
        break;
      }
    }

    // Read one or more consecutive {...} arguments; keep the last one as the unwrapped body.
    let lastInnerStart = -1;
    let lastInnerEnd = -1;
    let endPos = -1;
    while (k < n) {
      while (k < n && (doc[k] === " " || doc[k] === "\t")) k++;
      if (k < n && doc[k] === "{") {
        const closeBrace = findMatchingDelim(doc, k, "{", "}");
        if (closeBrace === -1) break;
        lastInnerStart = k + 1;
        lastInnerEnd = closeBrace;
        endPos = closeBrace + 1;
        k = closeBrace + 1;
      } else {
        break;
      }
    }

    if (endPos !== -1 && i <= pos && pos <= endPos) {
      if (!best || endPos - i < best.to - best.from) {
        best = { from: i, to: endPos, innerStart: lastInnerStart, innerEnd: lastInnerEnd };
      }
    }

    i = j - 1;
  }

  if (!best) return null;
  const inner = doc.slice(best.innerStart, best.innerEnd);
  const relCursor = Math.min(Math.max(0, pos - best.innerStart), inner.length);
  return {
    changes: { from: best.from, to: best.to, insert: inner },
    selection: { anchor: best.from + relCursor },
    scrollIntoView: true,
    userEvent: "delete",
  };
}

const MATRIX_ENV_CYCLE = ["pmatrix", "bmatrix", "Bmatrix", "vmatrix", "Vmatrix", "matrix"] as const;

/**
 * Cycles the enclosing LaTeX matrix environment through
 * `pmatrix` → `bmatrix` → `Bmatrix` → `vmatrix` → `Vmatrix` → `matrix` → `pmatrix`,
 * preserving any trailing `*` (e.g. `mathtools` starred matrices).
 */
export function cycleMatrixEnvironment(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const pair = findEnclosingEnvPair(state.doc.toString(), pos);
  if (!pair) return null;

  const starred = pair.open.name.endsWith("*");
  const base = starred ? pair.open.name.slice(0, -1) : pair.open.name;
  const idx = MATRIX_ENV_CYCLE.indexOf(base as (typeof MATRIX_ENV_CYCLE)[number]);
  if (idx === -1) return null;

  const nextName = `${MATRIX_ENV_CYCLE[(idx + 1) % MATRIX_ENV_CYCLE.length]!}${starred ? "*" : ""}`;
  const openText = state.doc.sliceString(pair.open.from, pair.open.to);
  const closeText = state.doc.sliceString(pair.close.from, pair.close.to);
  return {
    changes: [
      {
        from: pair.open.from,
        to: pair.open.to,
        insert: openText.replace(`\\begin{${pair.open.name}}`, `\\begin{${nextName}}`),
      },
      {
        from: pair.close.from,
        to: pair.close.to,
        insert: closeText.replace(`\\end{${pair.close.name}}`, `\\end{${nextName}}`),
      },
    ],
    userEvent: "input",
  };
}

/**
 * Toggles inline math delimiters between `$…$` and `\(…\)` at the cursor (or across the
 * active selection). When a non-math selection is active, wraps it in `$…$`.
 */
export function toggleInlineMathDelimiters(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  const docText = state.doc.toString();

  if (sel.empty) {
    const hit = findMathAt(docText, sel.head);
    if (!hit || hit.displayMode) return null;
    const raw = docText.slice(hit.from, hit.to);
    let replacement: string | null = null;
    if (raw.startsWith("$") && raw.endsWith("$") && raw.length >= 2) {
      replacement = `\\(${raw.slice(1, -1)}\\)`;
    } else if (raw.startsWith("\\(") && raw.endsWith("\\)") && raw.length >= 4) {
      replacement = `$${raw.slice(2, -2)}$`;
    }
    if (!replacement) return null;
    return {
      changes: { from: hit.from, to: hit.to, insert: replacement },
      selection: { anchor: hit.from + replacement.length },
      scrollIntoView: true,
      userEvent: "input",
    };
  }

  const selected = state.doc.sliceString(sel.from, sel.to);
  let insert: string;
  if (
    selected.startsWith("$") &&
    selected.endsWith("$") &&
    !selected.startsWith("$$") &&
    selected.length >= 2
  ) {
    insert = `\\(${selected.slice(1, -1)}\\)`;
  } else if (selected.startsWith("\\(") && selected.endsWith("\\)") && selected.length >= 4) {
    insert = `$${selected.slice(2, -2)}$`;
  } else {
    insert = `$${selected}$`;
  }

  return {
    changes: { from: sel.from, to: sel.to, insert },
    selection: { anchor: sel.from, head: sel.from + insert.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

const CITE_CMD_CYCLE = ["cite", "citep", "citet", "parencite", "textcite", "autocite"] as const;
const REF_CMD_CYCLE = ["ref", "eqref", "cref", "Cref", "autoref", "pageref"] as const;

function cycleCommandVariantAtCursor(
  state: EditorState,
  cycle: readonly string[],
): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const line = state.doc.lineAt(pos);
  const rel = pos - line.from;
  const re = new RegExp(`\\\\(${cycle.join("|")})(?:\\[[^\\]]*\\])*\\{[^{}]*\\}`, "g");

  let match: RegExpExecArray | null;
  while ((match = re.exec(line.text)) !== null) {
    const start = match.index;
    const end = start + match[0].length;
    if (start <= rel && rel <= end) {
      const current = match[1]!;
      const idx = cycle.indexOf(current);
      if (idx === -1) return null;
      const next = cycle[(idx + 1) % cycle.length]!;
      const cmdFrom = line.from + start + 1;
      const cmdTo = cmdFrom + current.length;
      const delta = next.length - current.length;
      return {
        changes: { from: cmdFrom, to: cmdTo, insert: next },
        selection: { anchor: pos > cmdTo ? pos + delta : cmdFrom + next.length },
        scrollIntoView: true,
        userEvent: "input",
      };
    }
  }
  return null;
}

/**
 * Cycles the LaTeX citation command under the cursor through
 * `\cite` → `\citep` → `\citet` → `\parencite` → `\textcite` → `\autocite` → `\cite`,
 * preserving optional `[...]` notes and citation keys.
 */
export function cycleCiteCommand(state: EditorState): TransactionSpec | null {
  return cycleCommandVariantAtCursor(state, CITE_CMD_CYCLE);
}

/**
 * Cycles the LaTeX cross-reference command under the cursor through
 * `\ref` → `\eqref` → `\cref` → `\Cref` → `\autoref` → `\pageref` → `\ref`.
 */
export function cycleRefCommand(state: EditorState): TransactionSpec | null {
  return cycleCommandVariantAtCursor(state, REF_CMD_CYCLE);
}

function readScriptAtomEnd(text: string, start: number): number {
  if (start >= text.length) return -1;
  const ch = text[start]!;
  if (ch === "{") {
    const close = findMatchingDelim(text, start, "{", "}");
    return close === -1 ? -1 : close + 1;
  }
  if (ch === "\\") {
    let j = start + 1;
    while (j < text.length && /[a-zA-Z]/.test(text[j]!)) j++;
    return j > start + 1 ? j : Math.min(start + 2, text.length);
  }
  return start + 1;
}

/**
 * Swaps an adjacent LaTeX subscript and superscript pair under the cursor
 * (e.g. `x_i^2` ↔ `x^2_i` or `\sum_{i=1}^{\infty}` ↔ `\sum^{\infty}_{i=1}`).
 */
export function swapSubSuperscript(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const line = state.doc.lineAt(pos);
  const text = line.text;
  const rel = pos - line.from;

  for (let i = 0; i < text.length; i++) {
    const firstOp = text[i];
    if (firstOp !== "_" && firstOp !== "^") continue;
    // Skip escaped \_ or \^.
    let bs = 0;
    for (let k = i - 1; k >= 0 && text[k] === "\\"; k--) bs++;
    if (bs % 2 === 1) continue;

    const firstEnd = readScriptAtomEnd(text, i + 1);
    if (firstEnd === -1) continue;

    let secondStart = firstEnd;
    while (secondStart < text.length && (text[secondStart] === " " || text[secondStart] === "\t")) {
      secondStart++;
    }
    const secondOp = text[secondStart];
    if ((firstOp === "_" && secondOp !== "^") || (firstOp === "^" && secondOp !== "_")) {
      continue;
    }

    const secondEnd = readScriptAtomEnd(text, secondStart + 1);
    if (secondEnd === -1) continue;

    if (i <= rel && rel <= secondEnd) {
      const firstPart = text.slice(i, firstEnd);
      const gap = text.slice(firstEnd, secondStart);
      const secondPart = text.slice(secondStart, secondEnd);
      const swapped = `${secondPart}${gap}${firstPart}`;
      return {
        changes: { from: line.from + i, to: line.from + secondEnd, insert: swapped },
        selection: { anchor: line.from + i + swapped.length },
        scrollIntoView: true,
        userEvent: "input",
      };
    }

    i = secondEnd - 1;
  }

  return null;
}

/**
 * Wraps the active selection in `\footnote{…}`, or inserts `\footnote{}` and
 * places the cursor inside the braces when the selection is empty.
 */
export function insertLatexFootnote(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  if (sel.empty) {
    const insert = "\\footnote{}";
    return {
      changes: { from: sel.from, to: sel.to, insert },
      selection: { anchor: sel.from + "\\footnote{".length },
      scrollIntoView: true,
      userEvent: "input",
    };
  }
  const selected = state.doc.sliceString(sel.from, sel.to);
  const insert = `\\footnote{${selected}}`;
  return {
    changes: { from: sel.from, to: sel.to, insert },
    selection: { anchor: sel.from + insert.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

const MATH_TEXT_CYCLE = ["text", "mathrm", "operatorname"] as const;

/**
 * Cycles `\text{…}` → `\mathrm{…}` → `\operatorname{…}` → `\text{…}` when the cursor
 * is inside one of those commands; otherwise wraps the selection in `\text{…}` (or
 * inserts `\text{}` with the cursor inside the braces).
 */
export function wrapOrCycleMathText(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  if (sel.empty) {
    const cycled = cycleCommandVariantAtCursor(state, MATH_TEXT_CYCLE);
    if (cycled) return cycled;
    const insert = "\\text{}";
    return {
      changes: { from: sel.from, to: sel.to, insert },
      selection: { anchor: sel.from + "\\text{".length },
      scrollIntoView: true,
      userEvent: "input",
    };
  }

  const selected = state.doc.sliceString(sel.from, sel.to);
  const wrapped = /^\\(text|mathrm|operatorname)\{([\s\S]*)\}$/.exec(selected);
  if (wrapped) {
    const idx = MATH_TEXT_CYCLE.indexOf(wrapped[1] as (typeof MATH_TEXT_CYCLE)[number]);
    const next = MATH_TEXT_CYCLE[(idx + 1) % MATH_TEXT_CYCLE.length]!;
    const insert = `\\${next}{${wrapped[2]!}}`;
    return {
      changes: { from: sel.from, to: sel.to, insert },
      selection: { anchor: sel.from, head: sel.from + insert.length },
      scrollIntoView: true,
      userEvent: "input",
    };
  }

  const insert = `\\text{${selected}}`;
  return {
    changes: { from: sel.from, to: sel.to, insert },
    selection: { anchor: sel.from, head: sel.from + insert.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

const MATH_FUNC_RE =
  /(?<![\\a-zA-Z])(arcsin|arccos|arctan|limsup|liminf|sinh|cosh|tanh|coth|sin|cos|tan|cot|sec|csc|log|ln|exp|lim|sup|inf|max|min|arg|det|dim|gcd|hom|ker|deg|Pr)(?![a-zA-Z])/g;

/**
 * Adds missing backslashes to standard LaTeX math function names (`sin` → `\sin`,
 * `log` → `\log`, `lim` → `\lim`, etc.) across the active selection or the enclosing
 * math block at the cursor, leaving already-escaped commands and `\text{…}` untouched.
 */
export function slashMathFunctions(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  let from = sel.from;
  let to = sel.to;

  if (sel.empty) {
    const hit = findMathAt(state.doc.toString(), sel.head);
    if (!hit) return null;
    from = hit.from;
    to = hit.to;
  }

  const original = state.doc.sliceString(from, to);
  // Protect \text{...}, \mathrm{...}, \begin{...}, \end{...}, \label{...} from replacement.
  const replaced = original
    .split(/(\\(?:text|mathrm|operatorname|begin|end|label)\{[^{}]*\})/g)
    .map((segment, idx) => (idx % 2 === 1 ? segment : segment.replace(MATH_FUNC_RE, "\\$1")))
    .join("");

  if (replaced === original) return null;
  return {
    changes: { from, to, insert: replaced },
    selection: sel.empty ? undefined : { anchor: from, head: from + replaced.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

const MATH_FONT_CYCLE = [
  "mathbf",
  "mathcal",
  "mathbb",
  "mathfrak",
  "mathsf",
  "mathtt",
  "boldsymbol",
] as const;

/**
 * Cycles the enclosing math font style (`\mathbf` → `\mathcal` → `\mathbb` →
 * `\mathfrak` → `\mathsf` → `\mathtt` → `\boldsymbol` → `\mathbf`), or wraps the
 * selection in `\mathbf{…}` (inserting `\mathbf{}` when selection is empty).
 */
export function cycleMathFont(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  if (sel.empty) {
    const cycled = cycleCommandVariantAtCursor(state, MATH_FONT_CYCLE);
    if (cycled) return cycled;
    const insert = "\\mathbf{}";
    return {
      changes: { from: sel.from, to: sel.to, insert },
      selection: { anchor: sel.from + "\\mathbf{".length },
      scrollIntoView: true,
      userEvent: "input",
    };
  }

  const selected = state.doc.sliceString(sel.from, sel.to);
  const wrapped = /^\\(mathbf|mathcal|mathbb|mathfrak|mathsf|mathtt|boldsymbol)\{([\s\S]*)\}$/.exec(
    selected,
  );
  if (wrapped) {
    const idx = MATH_FONT_CYCLE.indexOf(wrapped[1] as (typeof MATH_FONT_CYCLE)[number]);
    const next = MATH_FONT_CYCLE[(idx + 1) % MATH_FONT_CYCLE.length]!;
    const insert = `\\${next}{${wrapped[2]!}}`;
    return {
      changes: { from: sel.from, to: sel.to, insert },
      selection: { anchor: sel.from, head: sel.from + insert.length },
      scrollIntoView: true,
      userEvent: "input",
    };
  }

  const insert = `\\mathbf{${selected}}`;
  return {
    changes: { from: sel.from, to: sel.to, insert },
    selection: { anchor: sel.from, head: sel.from + insert.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

/**
 * Replaces bare `*` multiplication operators with `\cdot` in the selection or enclosing
 * math block (preserving starred environments and `^*`), or toggles `\cdot` ↔ `\times`
 * when no bare `*` operators are present.
 */
export function cycleMathMultiply(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  let from = sel.from;
  let to = sel.to;

  if (sel.empty) {
    const hit = findMathAt(state.doc.toString(), sel.head);
    if (!hit) return null;
    from = hit.from;
    to = hit.to;
  }

  const original = state.doc.sliceString(from, to);
  const segments = original.split(/(\\(?:begin|end)\{[^{}]*\}|\^\*)/g);
  const bareStarRe = /(?<![\\^])\s*\*\s*/g;
  const hasBareStar = segments.some((seg, idx) => idx % 2 === 0 && bareStarRe.test(seg));

  let replaced: string;
  if (hasBareStar) {
    replaced = segments
      .map((seg, idx) => (idx % 2 === 1 ? seg : seg.replace(/(?<![\\^])\s*\*\s*/g, " \\cdot ")))
      .join("");
  } else if (/\\cdot\b/.test(original)) {
    replaced = segments
      .map((seg, idx) => (idx % 2 === 1 ? seg : seg.replace(/\\cdot\b/g, "\\times")))
      .join("");
  } else if (/\\times\b/.test(original)) {
    replaced = segments
      .map((seg, idx) => (idx % 2 === 1 ? seg : seg.replace(/\\times\b/g, "\\cdot")))
      .join("");
  } else {
    return null;
  }

  if (replaced === original) return null;
  return {
    changes: { from, to, insert: replaced },
    selection: sel.empty ? undefined : { anchor: from, head: from + replaced.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

/**
 * Wraps a plain `http(s)://…` URL under the cursor or in the selection in `\url{…}`,
 * or toggles an enclosing `\url{…}` ↔ `\href{…}{link}` at the cursor.
 */
export function linkifyUrlToLatex(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  const line = state.doc.lineAt(sel.head);
  const rel = sel.head - line.from;

  if (sel.empty) {
    // 1. Toggle \href{url}{label} -> \url{url}
    const hrefRe = /\\href\{([^{}]+)\}\{([^{}]*)\}/g;
    let m: RegExpExecArray | null;
    while ((m = hrefRe.exec(line.text)) !== null) {
      const start = m.index;
      const end = start + m[0].length;
      if (start <= rel && rel <= end) {
        const insert = `\\url{${m[1]!}}`;
        return {
          changes: { from: line.from + start, to: line.from + end, insert },
          selection: { anchor: line.from + start + insert.length },
          scrollIntoView: true,
          userEvent: "input",
        };
      }
    }

    // 2. Toggle \url{url} -> \href{url}{link} (selecting "link")
    const urlMacroRe = /\\url\{([^{}]+)\}/g;
    while ((m = urlMacroRe.exec(line.text)) !== null) {
      const start = m.index;
      const end = start + m[0].length;
      if (start <= rel && rel <= end) {
        const prefix = `\\href{${m[1]!}}{`;
        const label = "link";
        const insert = `${prefix}${label}}`;
        return {
          changes: { from: line.from + start, to: line.from + end, insert },
          selection: {
            anchor: line.from + start + prefix.length,
            head: line.from + start + prefix.length + label.length,
          },
          scrollIntoView: true,
          userEvent: "input",
        };
      }
    }

    // 3. Wrap bare http(s)://... URL under cursor in \url{...}
    const bareUrlRe = /https?:\/\/[^\s<>"{}|\\^`[\]]+/g;
    while ((m = bareUrlRe.exec(line.text)) !== null) {
      const cleaned = m[0].replace(/[.,;:!?)]+$/, "");
      const start = m.index;
      const end = start + cleaned.length;
      if (start <= rel && rel <= end) {
        const insert = `\\url{${cleaned}}`;
        return {
          changes: { from: line.from + start, to: line.from + end, insert },
          selection: { anchor: line.from + start + insert.length },
          scrollIntoView: true,
          userEvent: "input",
        };
      }
    }
    return null;
  }

  const selected = state.doc.sliceString(sel.from, sel.to).trim();
  if (/^https?:\/\/\S+$/.test(selected)) {
    const cleaned = selected.replace(/[.,;:!?)]+$/, "");
    const insert = `\\url{${cleaned}}`;
    return {
      changes: { from: sel.from, to: sel.to, insert },
      selection: { anchor: sel.from, head: sel.from + insert.length },
      scrollIntoView: true,
      userEvent: "input",
    };
  }
  return null;
}

const TEXT_STYLE_CYCLE = ["emph", "textbf", "textit", "texttt", "underline", "textsc"] as const;

/**
 * Cycles the enclosing LaTeX text style command (`\emph` → `\textbf` → `\textit` →
 * `\texttt` → `\underline` → `\textsc` → `\emph`), or wraps the selection in `\emph{…}`.
 */
export function cycleTextStyle(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  if (sel.empty) {
    return cycleCommandVariantAtCursor(state, TEXT_STYLE_CYCLE);
  }

  const selected = state.doc.sliceString(sel.from, sel.to);
  const wrapped = /^\\(emph|textbf|textit|texttt|underline|textsc)\{([\s\S]*)\}$/.exec(selected);
  if (wrapped) {
    const idx = TEXT_STYLE_CYCLE.indexOf(wrapped[1] as (typeof TEXT_STYLE_CYCLE)[number]);
    const next = TEXT_STYLE_CYCLE[(idx + 1) % TEXT_STYLE_CYCLE.length]!;
    const insert = `\\${next}{${wrapped[2]!}}`;
    return {
      changes: { from: sel.from, to: sel.to, insert },
      selection: { anchor: sel.from, head: sel.from + insert.length },
      scrollIntoView: true,
      userEvent: "input",
    };
  }

  const insert = `\\emph{${selected}}`;
  return {
    changes: { from: sel.from, to: sel.to, insert },
    selection: { anchor: sel.from, head: sel.from + insert.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

const RELATION_CYCLES: ReadonlyArray<readonly string[]> = [
  ["\\le", "\\ge", "\\ne", "\\approx", "\\equiv", "\\sim"],
  ["\\to", "\\Rightarrow", "\\leftrightarrow", "\\Leftrightarrow", "\\mapsto"],
];

const ASCII_RELATION_UPGRADES: Record<string, string> = {
  "<=": "\\le",
  ">=": "\\ge",
  "!=": "\\ne",
  "->": "\\to",
  "=>": "\\Rightarrow",
  "<->": "\\leftrightarrow",
  "<=>": "\\Leftrightarrow",
};

const RELATION_TOKEN_RE =
  /\\(?:leq|le|geq|ge|neq|ne|approx|equiv|sim|to|rightarrow|Rightarrow|leftrightarrow|Leftrightarrow|mapsto)\b|<=>|<->|<=|>=|!=|->|=>/g;

/**
 * Upgrades an ASCII math relation/arrow under the cursor (`<=` → `\le`, `->` → `\to`,
 * `=>` → `\Rightarrow`, `!=` → `\ne`, etc.) or cycles the LaTeX relation/arrow token
 * through its semantic group.
 */
export function cycleMathRelation(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const line = state.doc.lineAt(pos);
  const rel = pos - line.from;

  RELATION_TOKEN_RE.lastIndex = 0;
  let match: RegExpExecArray | null;
  while ((match = RELATION_TOKEN_RE.exec(line.text)) !== null) {
    const start = match.index;
    const end = start + match[0].length;
    if (start <= rel && rel <= end) {
      const token = match[0];
      let next: string | undefined = ASCII_RELATION_UPGRADES[token];
      if (!next) {
        const canonical =
          token === "\\leq"
            ? "\\le"
            : token === "\\geq"
              ? "\\ge"
              : token === "\\neq"
                ? "\\ne"
                : token === "\\rightarrow"
                  ? "\\to"
                  : token;
        for (const group of RELATION_CYCLES) {
          const idx = group.indexOf(canonical);
          if (idx !== -1) {
            next = group[(idx + 1) % group.length];
            break;
          }
        }
      }
      if (!next) return null;
      return {
        changes: { from: line.from + start, to: line.from + end, insert: next },
        selection: { anchor: line.from + start + next.length },
        scrollIntoView: true,
        userEvent: "input",
      };
    }
  }
  return null;
}

/**
 * Toggles `\displaystyle ` at the beginning of the enclosing inline math block
 * (`$\sum x_i$` ↔ `$\displaystyle \sum x_i$`).
 */
export function toggleDisplayStyle(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const docText = state.doc.toString();
  const hit = findMathAt(docText, pos);
  if (!hit || hit.displayMode) return null;

  const raw = docText.slice(hit.from, hit.to);
  let openLen: number;
  let closeLen: number;
  if (raw.startsWith("$") && raw.endsWith("$") && raw.length >= 2) {
    openLen = 1;
    closeLen = 1;
  } else if (raw.startsWith("\\(") && raw.endsWith("\\)") && raw.length >= 4) {
    openLen = 2;
    closeLen = 2;
  } else {
    return null;
  }

  const inner = raw.slice(openLen, raw.length - closeLen);
  const open = raw.slice(0, openLen);
  const close = raw.slice(raw.length - closeLen);

  let nextInner: string;
  if (/^\s*\\displaystyle\b\s*/.test(inner)) {
    nextInner = inner.replace(/^\s*\\displaystyle\b\s*/, "");
  } else {
    nextInner = `\\displaystyle ${inner.replace(/^\s+/, "")}`;
  }

  const insert = `${open}${nextInner}${close}`;
  return {
    changes: { from: hit.from, to: hit.to, insert },
    selection: { anchor: hit.from + openLen + nextInner.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

const MATH_ACCENT_CYCLE = [
  "hat",
  "tilde",
  "bar",
  "vec",
  "dot",
  "ddot",
  "overline",
  "widehat",
  "widetilde",
] as const;

/**
 * Cycles the enclosing LaTeX math accent command (`\hat` → `\tilde` → `\bar` → `\vec` →
 * `\dot` → `\ddot` → `\overline` → `\widehat` → `\widetilde`), or wraps the active
 * selection in `\hat{…}`.
 */
export function cycleMathAccent(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  if (sel.empty) {
    return cycleCommandVariantAtCursor(state, MATH_ACCENT_CYCLE);
  }

  const selected = state.doc.sliceString(sel.from, sel.to);
  const wrapped = /^\\(hat|tilde|bar|vec|dot|ddot|overline|widehat|widetilde)\{([\s\S]*)\}$/.exec(
    selected,
  );
  if (wrapped) {
    const idx = MATH_ACCENT_CYCLE.indexOf(wrapped[1] as (typeof MATH_ACCENT_CYCLE)[number]);
    const next = MATH_ACCENT_CYCLE[(idx + 1) % MATH_ACCENT_CYCLE.length]!;
    const insert = `\\${next}{${wrapped[2]!}}`;
    return {
      changes: { from: sel.from, to: sel.to, insert },
      selection: { anchor: sel.from, head: sel.from + insert.length },
      scrollIntoView: true,
      userEvent: "input",
    };
  }

  const insert = `\\hat{${selected}}`;
  return {
    changes: { from: sel.from, to: sel.to, insert },
    selection: { anchor: sel.from, head: sel.from + insert.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

const BIG_OPERATOR_CYCLE = [
  "\\sum",
  "\\prod",
  "\\int",
  "\\iint",
  "\\oint",
  "\\bigcup",
  "\\bigcap",
  "\\bigoplus",
  "\\bigotimes",
] as const;

const BIG_OPERATOR_RE =
  /\\(?:sum|prod|int|iint|oint|bigcup|bigcap|bigoplus|bigotimes)(?![a-zA-Z])/g;

/**
 * Cycles a LaTeX big math operator under the cursor (`\sum` → `\prod` → `\int` →
 * `\iint` → `\oint` → `\bigcup` → `\bigcap` → `\bigoplus` → `\bigotimes`), or inserts
 * `\sum_{i=1}^{n}` when the cursor is not on a big operator.
 */
export function cycleBigOperator(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  const pos = sel.head;
  const line = state.doc.lineAt(pos);
  const rel = pos - line.from;

  BIG_OPERATOR_RE.lastIndex = 0;
  let match: RegExpExecArray | null;
  while ((match = BIG_OPERATOR_RE.exec(line.text)) !== null) {
    const start = match.index;
    const end = start + match[0].length;
    if (start <= rel && rel <= end) {
      const idx = BIG_OPERATOR_CYCLE.indexOf(match[0] as (typeof BIG_OPERATOR_CYCLE)[number]);
      if (idx === -1) return null;
      const next = BIG_OPERATOR_CYCLE[(idx + 1) % BIG_OPERATOR_CYCLE.length]!;
      return {
        changes: { from: line.from + start, to: line.from + end, insert: next },
        selection: { anchor: line.from + start + next.length },
        scrollIntoView: true,
        userEvent: "input",
      };
    }
  }

  const insert = "\\sum_{i=1}^{n}";
  return {
    changes: { from: sel.from, to: sel.to, insert },
    selection: { anchor: sel.from + insert.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

const LATEX_DOTS_CYCLE = ["\\dots", "\\cdots", "\\ldots", "\\vdots", "\\ddots"] as const;
const LATEX_DOTS_RE = /\\(?:dots|cdots|ldots|vdots|ddots)(?![a-zA-Z])|\.\.\./g;

/**
 * Upgrades `...` under the cursor to `\dots` and cycles through
 * `\dots` → `\cdots` → `\ldots` → `\vdots` → `\ddots` → `\dots`.
 */
export function cycleLatexDots(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const line = state.doc.lineAt(pos);
  const rel = pos - line.from;

  LATEX_DOTS_RE.lastIndex = 0;
  let match: RegExpExecArray | null;
  while ((match = LATEX_DOTS_RE.exec(line.text)) !== null) {
    const start = match.index;
    const end = start + match[0].length;
    if (start <= rel && rel <= end) {
      const token = match[0];
      const next =
        token === "..."
          ? "\\dots"
          : LATEX_DOTS_CYCLE[
              (LATEX_DOTS_CYCLE.indexOf(token as (typeof LATEX_DOTS_CYCLE)[number]) + 1) %
                LATEX_DOTS_CYCLE.length
            ]!;
      return {
        changes: { from: line.from + start, to: line.from + end, insert: next },
        selection: { anchor: line.from + start + next.length },
        scrollIntoView: true,
        userEvent: "input",
      };
    }
  }
  return null;
}

/**
 * Toggles enclosing display math delimiters between `\[…\]` and `$$…$$`.
 */
export function toggleDisplayMathDelimiters(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const docText = state.doc.toString();
  const hit = findMathAt(docText, pos);
  if (!hit || !hit.displayMode) return null;

  const raw = docText.slice(hit.from, hit.to);
  let next: string | null = null;
  if (raw.startsWith("$$") && raw.endsWith("$$") && raw.length >= 4) {
    next = `\\[${raw.slice(2, -2)}\\]`;
  } else if (raw.startsWith("\\[") && raw.endsWith("\\]") && raw.length >= 4) {
    next = `$$${raw.slice(2, -2)}$$`;
  }
  if (!next) return null;

  return {
    changes: { from: hit.from, to: hit.to, insert: next },
    selection: { anchor: Math.min(pos, hit.from + next.length - 2) },
    scrollIntoView: true,
    userEvent: "input",
  };
}

const SET_OP_CYCLES: ReadonlyArray<readonly string[]> = [
  [
    "\\in",
    "\\notin",
    "\\subset",
    "\\subseteq",
    "\\supset",
    "\\supseteq",
    "\\cup",
    "\\cap",
    "\\setminus",
  ],
  ["\\forall", "\\exists", "\\neg", "\\land", "\\lor", "\\implies", "\\iff"],
];

const SET_OP_RE =
  /\\(?:notin|subseteq|subset|supseteq|supset|setminus|implies|forall|exists|in|cup|cap|neg|land|lor|iff)(?![a-zA-Z])/g;

/**
 * Cycles a LaTeX set or logic operator under the cursor through its semantic group
 * (`\in` → `\notin` → `\subset` → `\subseteq` → `\supset` → `\supseteq` → `\cup` → `\cap` → `\setminus`,
 * or `\forall` → `\exists` → `\neg` → `\land` → `\lor` → `\implies` → `\iff`).
 */
export function cycleSetOperator(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const line = state.doc.lineAt(pos);
  const rel = pos - line.from;

  SET_OP_RE.lastIndex = 0;
  let match: RegExpExecArray | null;
  while ((match = SET_OP_RE.exec(line.text)) !== null) {
    const start = match.index;
    const end = start + match[0].length;
    if (start <= rel && rel <= end) {
      const token = match[0];
      for (const group of SET_OP_CYCLES) {
        const idx = group.indexOf(token);
        if (idx !== -1) {
          const next = group[(idx + 1) % group.length]!;
          return {
            changes: { from: line.from + start, to: line.from + end, insert: next },
            selection: { anchor: line.from + start + next.length },
            scrollIntoView: true,
            userEvent: "input",
          };
        }
      }
    }
  }
  return null;
}

const SQRT_CMD_RE = /\\sqrt(\[[^\]]*\])?\{([^{}]*)\}/g;

/**
 * Wraps the active selection in `\sqrt{…}`, or cycles an enclosing/selected `\sqrt`
 * through `\sqrt{x}` → `\sqrt[n]{x}` → `x`. When selection is empty and outside `\sqrt`,
 * inserts `\sqrt{}` with the cursor inside the braces.
 */
export function toggleSqrt(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  const line = state.doc.lineAt(sel.head);

  if (sel.empty) {
    const rel = sel.head - line.from;
    SQRT_CMD_RE.lastIndex = 0;
    let match: RegExpExecArray | null;
    while ((match = SQRT_CMD_RE.exec(line.text)) !== null) {
      const start = match.index;
      const end = start + match[0].length;
      if (start <= rel && rel <= end) {
        const opt = match[1];
        const body = match[2]!;
        const insert = opt ? body : `\\sqrt[n]{${body}}`;
        return {
          changes: { from: line.from + start, to: line.from + end, insert },
          selection: { anchor: line.from + start + insert.length },
          scrollIntoView: true,
          userEvent: "input",
        };
      }
    }
    const insert = "\\sqrt{}";
    return {
      changes: { from: sel.from, to: sel.to, insert },
      selection: { anchor: sel.from + "\\sqrt{".length },
      scrollIntoView: true,
      userEvent: "input",
    };
  }

  const selected = state.doc.sliceString(sel.from, sel.to);
  const m = /^\\sqrt(\[[^\]]*\])?\{([\s\S]*)\}$/.exec(selected);
  const insert = m ? (m[1] ? m[2]! : `\\sqrt[n]{${m[2]!}}`) : `\\sqrt{${selected}}`;
  return {
    changes: { from: sel.from, to: sel.to, insert },
    selection: { anchor: sel.from, head: sel.from + insert.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

const MATH_SPACE_CYCLE = ["\\,", "\\:", "\\;", "\\quad", "\\qquad", "\\!"] as const;
const MATH_SPACE_RE = /\\(?:qquad|quad)(?![a-zA-Z])|\\[,:;!]/g;

/**
 * Inserts `\,` or cycles a LaTeX math spacing command under the cursor through
 * `\,` → `\:` → `\;` → `\quad` → `\qquad` → `\!` → `\,`.
 */
export function cycleMathSpace(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  const pos = sel.head;
  const line = state.doc.lineAt(pos);
  const rel = pos - line.from;

  MATH_SPACE_RE.lastIndex = 0;
  let match: RegExpExecArray | null;
  while ((match = MATH_SPACE_RE.exec(line.text)) !== null) {
    const start = match.index;
    const end = start + match[0].length;
    if (start <= rel && rel <= end) {
      const idx = MATH_SPACE_CYCLE.indexOf(match[0] as (typeof MATH_SPACE_CYCLE)[number]);
      if (idx === -1) return null;
      const next = MATH_SPACE_CYCLE[(idx + 1) % MATH_SPACE_CYCLE.length]!;
      const needsSpace = /[a-zA-Z]$/.test(next) && /[a-zA-Z]/.test(line.text[end] ?? "");
      const insert = needsSpace ? `${next} ` : next;
      return {
        changes: { from: line.from + start, to: line.from + end, insert },
        selection: { anchor: line.from + start + next.length },
        scrollIntoView: true,
        userEvent: "input",
      };
    }
  }

  const insert = "\\,";
  return {
    changes: { from: sel.from, to: sel.to, insert },
    selection: { anchor: sel.from + insert.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

const GREEK_TOGGLE_MAP: Record<string, string> = {
  "\\gamma": "\\Gamma",
  "\\Gamma": "\\gamma",
  "\\delta": "\\Delta",
  "\\Delta": "\\delta",
  "\\theta": "\\Theta",
  "\\Theta": "\\vartheta",
  "\\vartheta": "\\theta",
  "\\lambda": "\\Lambda",
  "\\Lambda": "\\lambda",
  "\\xi": "\\Xi",
  "\\Xi": "\\xi",
  "\\pi": "\\Pi",
  "\\Pi": "\\pi",
  "\\sigma": "\\Sigma",
  "\\Sigma": "\\varsigma",
  "\\varsigma": "\\sigma",
  "\\upsilon": "\\Upsilon",
  "\\Upsilon": "\\upsilon",
  "\\phi": "\\Phi",
  "\\Phi": "\\varphi",
  "\\varphi": "\\phi",
  "\\psi": "\\Psi",
  "\\Psi": "\\psi",
  "\\omega": "\\Omega",
  "\\Omega": "\\omega",
  "\\epsilon": "\\varepsilon",
  "\\varepsilon": "\\epsilon",
  "\\rho": "\\varrho",
  "\\varrho": "\\rho",
};

const GREEK_CMD_RE = /\\[a-zA-Z]+(?![a-zA-Z])/g;

/**
 * Toggles a LaTeX Greek letter macro under the cursor between lowercase, uppercase,
 * and `var` variants (e.g. `\delta` ↔ `\Delta`, `\phi` → `\Phi` → `\varphi`, `\epsilon` ↔ `\varepsilon`).
 */
export function toggleGreekCase(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const line = state.doc.lineAt(pos);
  const rel = pos - line.from;

  GREEK_CMD_RE.lastIndex = 0;
  let match: RegExpExecArray | null;
  while ((match = GREEK_CMD_RE.exec(line.text)) !== null) {
    const start = match.index;
    const end = start + match[0].length;
    if (start <= rel && rel <= end) {
      const next = GREEK_TOGGLE_MAP[match[0]];
      if (!next) return null;
      return {
        changes: { from: line.from + start, to: line.from + end, insert: next },
        selection: { anchor: line.from + start + next.length },
        scrollIntoView: true,
        userEvent: "input",
      };
    }
  }
  return null;
}

const LIMITS_OPERATOR_RE =
  /\\(?:sum|prod|coprod|iiint|iint|int|oint|limsup|liminf|lim|sup|inf|max|min|bigcup|bigcap|bigoplus|bigotimes|bigsqcup|bigvee|bigwedge)(?![a-zA-Z])(\\limits(?![a-zA-Z])|\\nolimits(?![a-zA-Z]))?/g;

/**
 * Cycles `\limits` / `\nolimits` on a big math operator under the cursor:
 * `\sum` → `\sum\limits` → `\sum\nolimits` → `\sum`.
 */
export function toggleMathLimits(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const line = state.doc.lineAt(pos);
  const rel = pos - line.from;

  LIMITS_OPERATOR_RE.lastIndex = 0;
  let match: RegExpExecArray | null;
  while ((match = LIMITS_OPERATOR_RE.exec(line.text)) !== null) {
    const start = match.index;
    const end = start + match[0].length;
    if (start <= rel && rel <= end) {
      const mod = match[1] ?? "";
      const base = mod ? match[0].slice(0, match[0].length - mod.length) : match[0];
      const nextMod = mod === "" ? "\\limits" : mod === "\\limits" ? "\\nolimits" : "";
      const nextText = base + nextMod;
      const needsSpace = nextMod.length > 0 && /[a-zA-Z]/.test(line.text[end] ?? "");
      const insert = needsSpace ? `${nextText} ` : nextText;
      return {
        changes: { from: line.from + start, to: line.from + end, insert },
        selection: { anchor: line.from + start + nextText.length },
        scrollIntoView: true,
        userEvent: "input",
      };
    }
  }
  return null;
}

const FRAC_CYCLE = ["\\frac", "\\dfrac", "\\tfrac", "\\cfrac"] as const;
const FRAC_CMD_RE = /\\(?:frac|dfrac|tfrac|cfrac)(?![a-zA-Z])/g;

function findBalancedBraceEnd(text: string, openIdx: number): number {
  if (text[openIdx] !== "{") return -1;
  let depth = 0;
  for (let i = openIdx; i < text.length; i++) {
    const ch = text[i];
    if (ch === "\\" && i + 1 < text.length) {
      i++;
      continue;
    }
    if (ch === "{") depth++;
    else if (ch === "}") {
      depth--;
      if (depth === 0) return i;
    }
  }
  return -1;
}

/**
 * Cycles the fraction command under or enclosing the cursor:
 * `\frac` → `\dfrac` → `\tfrac` → `\cfrac` → `\frac`.
 */
export function cycleFracCommand(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const line = state.doc.lineAt(pos);
  const rel = pos - line.from;

  FRAC_CMD_RE.lastIndex = 0;
  let best: { start: number; end: number; cmd: string; spanEnd: number } | null = null;
  let match: RegExpExecArray | null;
  while ((match = FRAC_CMD_RE.exec(line.text)) !== null) {
    const start = match.index;
    const end = start + match[0].length;
    let spanEnd = end;
    let i = end;
    while (i < line.text.length && line.text[i] === " ") i++;
    const numEnd = findBalancedBraceEnd(line.text, i);
    if (numEnd !== -1) {
      let j = numEnd + 1;
      while (j < line.text.length && line.text[j] === " ") j++;
      const denEnd = findBalancedBraceEnd(line.text, j);
      if (denEnd !== -1) spanEnd = denEnd + 1;
    }
    if (start <= rel && rel <= spanEnd) {
      if (!best || spanEnd - start <= best.spanEnd - best.start) {
        best = { start, end, cmd: match[0], spanEnd };
      }
    }
  }

  if (!best) return null;
  const idx = FRAC_CYCLE.indexOf(best.cmd as (typeof FRAC_CYCLE)[number]);
  if (idx === -1) return null;
  const next = FRAC_CYCLE[(idx + 1) % FRAC_CYCLE.length]!;
  const delta = next.length - best.cmd.length;
  const newAnchor = rel <= best.end ? line.from + best.start + next.length : pos + delta;
  return {
    changes: { from: line.from + best.start, to: line.from + best.end, insert: next },
    selection: { anchor: newAnchor },
    scrollIntoView: true,
    userEvent: "input",
  };
}

const BINOM_CYCLE = ["\\binom", "\\dbinom", "\\tbinom"] as const;
const BINOM_CMD_RE = /\\(?:binom|dbinom|tbinom)(?![a-zA-Z])/g;

/**
 * Cycles the binomial coefficient command under or enclosing the cursor:
 * `\binom` → `\dbinom` → `\tbinom` → `\binom`.
 */
export function cycleBinomCommand(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const line = state.doc.lineAt(pos);
  const rel = pos - line.from;

  BINOM_CMD_RE.lastIndex = 0;
  let best: { start: number; end: number; cmd: string; spanEnd: number } | null = null;
  let match: RegExpExecArray | null;
  while ((match = BINOM_CMD_RE.exec(line.text)) !== null) {
    const start = match.index;
    const end = start + match[0].length;
    let spanEnd = end;
    let i = end;
    while (i < line.text.length && line.text[i] === " ") i++;
    const topEnd = findBalancedBraceEnd(line.text, i);
    if (topEnd !== -1) {
      let j = topEnd + 1;
      while (j < line.text.length && line.text[j] === " ") j++;
      const botEnd = findBalancedBraceEnd(line.text, j);
      if (botEnd !== -1) spanEnd = botEnd + 1;
    }
    if (start <= rel && rel <= spanEnd) {
      if (!best || spanEnd - start <= best.spanEnd - best.start) {
        best = { start, end, cmd: match[0], spanEnd };
      }
    }
  }

  if (!best) return null;
  const idx = BINOM_CYCLE.indexOf(best.cmd as (typeof BINOM_CYCLE)[number]);
  if (idx === -1) return null;
  const next = BINOM_CYCLE[(idx + 1) % BINOM_CYCLE.length]!;
  const delta = next.length - best.cmd.length;
  const newAnchor = rel <= best.end ? line.from + best.start + next.length : pos + delta;
  return {
    changes: { from: line.from + best.start, to: line.from + best.end, insert: next },
    selection: { anchor: newAnchor },
    scrollIntoView: true,
    userEvent: "input",
  };
}

const BRACE_ANNOT_CYCLE = ["\\overbrace", "\\underbrace", "\\overline", "\\underline"] as const;
const BRACE_ANNOT_RE = /\\(?:overbrace|underbrace|overline|underline)(?![a-zA-Z])/g;

/**
 * Cycles or wraps horizontal math annotations:
 * `\overbrace{…}` → `\underbrace{…}` → `\overline{…}` → `\underline{…}` → unwrapped.
 */
export function cycleBraceAnnotation(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  const pos = sel.head;
  const line = state.doc.lineAt(pos);
  const rel = pos - line.from;

  BRACE_ANNOT_RE.lastIndex = 0;
  let best: {
    start: number;
    end: number;
    cmd: string;
    openBrace: number;
    closeBrace: number;
  } | null = null;
  let match: RegExpExecArray | null;
  while ((match = BRACE_ANNOT_RE.exec(line.text)) !== null) {
    const start = match.index;
    const end = start + match[0].length;
    let i = end;
    while (i < line.text.length && line.text[i] === " ") i++;
    const closeBrace = findBalancedBraceEnd(line.text, i);
    if (closeBrace === -1) continue;
    const spanEnd = closeBrace + 1;
    if (start <= rel && rel <= spanEnd) {
      if (!best || spanEnd - start <= best.closeBrace + 1 - best.start) {
        best = { start, end, cmd: match[0], openBrace: i, closeBrace };
      }
    }
  }

  if (best) {
    const idx = BRACE_ANNOT_CYCLE.indexOf(best.cmd as (typeof BRACE_ANNOT_CYCLE)[number]);
    if (idx === -1) return null;
    if (idx === BRACE_ANNOT_CYCLE.length - 1) {
      const inner = line.text.slice(best.openBrace + 1, best.closeBrace);
      return {
        changes: {
          from: line.from + best.start,
          to: line.from + best.closeBrace + 1,
          insert: inner,
        },
        selection: { anchor: line.from + best.start, head: line.from + best.start + inner.length },
        scrollIntoView: true,
        userEvent: "input",
      };
    }
    const next = BRACE_ANNOT_CYCLE[idx + 1]!;
    const delta = next.length - best.cmd.length;
    const newAnchor = rel <= best.end ? line.from + best.start + next.length : pos + delta;
    return {
      changes: { from: line.from + best.start, to: line.from + best.end, insert: next },
      selection: { anchor: newAnchor },
      scrollIntoView: true,
      userEvent: "input",
    };
  }

  if (sel.empty) return null;
  const selected = state.doc.sliceString(sel.from, sel.to);
  const insert = `\\overbrace{${selected}}`;
  return {
    changes: { from: sel.from, to: sel.to, insert },
    selection: {
      anchor: sel.from + "\\overbrace{".length,
      head: sel.from + "\\overbrace{".length + selected.length,
    },
    scrollIntoView: true,
    userEvent: "input",
  };
}
