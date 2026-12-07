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
