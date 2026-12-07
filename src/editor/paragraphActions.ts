import type { EditorState, TransactionSpec } from "@codemirror/state";

const BLOCK_BOUNDARY_RE =
  /^\s*(?:$|%|\\(?:begin|end|part|chapter|section|subsection|subsubsection|paragraph|subparagraph|item|caption|label|maketitle|tableofcontents|documentclass|usepackage)\b|\\\[|\\\])/;

function tokenizeProse(text: string): string[] {
  const tokens: string[] = [];
  let i = 0;
  const n = text.length;
  while (i < n) {
    while (i < n && /\s/.test(text[i]!)) i++;
    if (i >= n) break;
    const start = i;
    let braceDepth = 0;
    let inMath = false;
    while (i < n) {
      const ch = text[i]!;
      if (ch === "\\" && i + 1 < n) {
        i += 2;
        continue;
      }
      if (ch === "$") {
        inMath = !inMath;
        i++;
        continue;
      }
      if (ch === "{") {
        braceDepth++;
        i++;
        continue;
      }
      if (ch === "}" && braceDepth > 0) {
        braceDepth--;
        i++;
        continue;
      }
      if (/\s/.test(ch) && braceDepth === 0 && !inMath) {
        break;
      }
      i++;
    }
    tokens.push(text.slice(start, i));
  }
  return tokens;
}

/**
 * Wraps prose text to `width` columns with `indent`, keeping inline `$...$` math
 * and `{...}` command arguments unbroken across line wraps.
 */
export function wrapLatexProse(text: string, width = 80, indent = ""): string {
  const tokens = tokenizeProse(text);
  if (tokens.length === 0) return "";
  const lines: string[] = [];
  let current = `${indent}${tokens[0]!}`;
  for (let i = 1; i < tokens.length; i++) {
    const token = tokens[i]!;
    if (current.length + 1 + token.length <= width) {
      current += ` ${token}`;
    } else {
      lines.push(current);
      current = `${indent}${token}`;
    }
  }
  lines.push(current);
  return lines.join("\n");
}

/**
 * Reflows (hard-wraps at 80 columns) the selected lines, or the current LaTeX prose
 * paragraph bounded by blank lines and structural LaTeX commands.
 */
export function reflowLatexParagraph(state: EditorState, width = 80): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  let startLine: number;
  let endLine: number;

  if (!sel.empty) {
    startLine = state.doc.lineAt(sel.from).number;
    const endPos = state.doc.lineAt(sel.to).from === sel.to ? sel.to - 1 : sel.to;
    endLine = state.doc.lineAt(endPos).number;
  } else {
    const cur = state.doc.lineAt(sel.head).number;
    if (BLOCK_BOUNDARY_RE.test(state.doc.line(cur).text)) return null;
    startLine = cur;
    while (startLine > 1 && !BLOCK_BOUNDARY_RE.test(state.doc.line(startLine - 1).text)) {
      startLine--;
    }
    endLine = cur;
    while (endLine < state.doc.lines && !BLOCK_BOUNDARY_RE.test(state.doc.line(endLine + 1).text)) {
      endLine++;
    }
  }

  const from = state.doc.line(startLine).from;
  const to = state.doc.line(endLine).to;
  const original = state.doc.sliceString(from, to);
  const indent = /^([ \t]*)/.exec(state.doc.line(startLine).text)?.[1] ?? "";
  const wrapped = wrapLatexProse(original, width, indent);
  if (!wrapped || wrapped === original) return null;

  return {
    changes: { from, to, insert: wrapped },
    selection: { anchor: from, head: from + wrapped.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

/**
 * Removes LaTeX `%` comments from `text`, preserving escaped `\%` and lines inside
 * `verbatim` / `lstlisting` / `minted` environments. Comment-only lines are dropped cleanly.
 */
export function stripLatexCommentsText(text: string): string {
  const lines = text.split("\n");
  const out: string[] = [];
  let rawEnv: string | null = null;

  for (const line of lines) {
    if (rawEnv) {
      out.push(line);
      if (new RegExp(`\\\\end\\{${rawEnv}\\}`).test(line)) {
        rawEnv = null;
      }
      continue;
    }

    const beginRaw = /\\begin\{(verbatim|lstlisting|minted)\*?\}/.exec(line);
    if (beginRaw) {
      rawEnv = beginRaw[1]!;
      out.push(line);
      if (new RegExp(`\\\\end\\{${rawEnv}\\*?\\}`).test(line)) {
        rawEnv = null;
      }
      continue;
    }

    // Comment-only line (starts with optional whitespace + unescaped %) -> drop whole line.
    if (/^\s*%/.test(line)) {
      continue;
    }

    // Find first unescaped % on the line.
    let cut = -1;
    for (let i = 0; i < line.length; i++) {
      if (line[i] === "\\") {
        i++;
        continue;
      }
      if (line[i] === "%") {
        cut = i;
        break;
      }
    }

    if (cut !== -1) {
      out.push(line.slice(0, cut).replace(/[ \t]+$/, ""));
    } else {
      out.push(line);
    }
  }

  return out.join("\n");
}

/**
 * Strips LaTeX `%` comments from the active selection, or the full document when empty.
 */
export function stripLatexComments(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  const from = sel.empty ? 0 : sel.from;
  const to = sel.empty ? state.doc.length : sel.to;
  const original = state.doc.sliceString(from, to);
  const cleaned = stripLatexCommentsText(original);
  if (cleaned === original) return null;
  return {
    changes: { from, to, insert: cleaned },
    userEvent: "delete",
  };
}
