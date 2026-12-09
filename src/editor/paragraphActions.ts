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

/**
 * Escapes unescaped LaTeX special characters (`%`, `&`, `_`, `#`, `$`, `~`, `^`)
 * in `text` without double-escaping sequences that are already escaped.
 */
export function escapeLatexSpecialsText(text: string): string {
  let out = text.replace(/(?<!\\)([%&_#$])/g, "\\$1");
  out = out.replace(/(?<!\\)~/g, "\\textasciitilde{}");
  out = out.replace(/(?<!\\)\^/g, "\\textasciicircum{}");
  return out;
}

/**
 * Escapes LaTeX special characters in the active selection (or current line when empty).
 */
export function escapeLatexSelection(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  const from = sel.empty ? state.doc.lineAt(sel.head).from : sel.from;
  const to = sel.empty ? state.doc.lineAt(sel.head).to : sel.to;
  const original = state.doc.sliceString(from, to);
  const escaped = escapeLatexSpecialsText(original);
  if (escaped === original) return null;
  return {
    changes: { from, to, insert: escaped },
    selection: { anchor: from, head: from + escaped.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

const USEPACKAGE_LINE_RE = /^\s*\\usepackage(?:\[[^\]]*\])?\{([^}]+)\}/;

function packageSortKey(line: string): { priority: number; name: string } {
  const raw = USEPACKAGE_LINE_RE.exec(line)?.[1] ?? "";
  const primary = raw.split(",")[0]!.trim().toLowerCase();
  // LaTeX requires hyperref near the end and cleveref after hyperref.
  const priority = primary === "cleveref" ? 2 : primary === "hyperref" ? 1 : 0;
  return { priority, name: primary };
}

/**
 * Sorts contiguous `\usepackage` blocks in the LaTeX preamble alphabetically by package name,
 * keeping `hyperref` and `cleveref` at the end to respect LaTeX load-order constraints.
 */
export function sortUsepackagePreamble(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const docText = state.doc.toString();
  const beginDocIdx = docText.indexOf("\\begin{document}");
  const limitLine = beginDocIdx === -1 ? state.doc.lines : state.doc.lineAt(beginDocIdx).number - 1;

  const changes: Array<{ from: number; to: number; insert: string }> = [];
  let lineNum = 1;
  while (lineNum <= limitLine) {
    if (!USEPACKAGE_LINE_RE.test(state.doc.line(lineNum).text)) {
      lineNum++;
      continue;
    }
    const blockStart = lineNum;
    const blockLines: string[] = [];
    while (lineNum <= limitLine && USEPACKAGE_LINE_RE.test(state.doc.line(lineNum).text)) {
      blockLines.push(state.doc.line(lineNum).text);
      lineNum++;
    }
    if (blockLines.length < 2) continue;

    const sorted = [...blockLines].sort((a, b) => {
      const ka = packageSortKey(a);
      const kb = packageSortKey(b);
      if (ka.priority !== kb.priority) return ka.priority - kb.priority;
      return ka.name.localeCompare(kb.name);
    });

    if (sorted.some((l, i) => l !== blockLines[i])) {
      const from = state.doc.line(blockStart).from;
      const to = state.doc.line(blockStart + blockLines.length - 1).to;
      changes.push({ from, to, insert: sorted.join("\n") });
    }
  }

  if (changes.length === 0) return null;
  return {
    changes,
    userEvent: "input",
  };
}

/**
 * Joins selected lines (or the current line with the next line when selection is empty)
 * into a single space-separated line, stripping leading indentation and duplicate `%` prefixes
 * when joining consecutive comment lines.
 */
export function joinSelectedLines(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  const startLine = state.doc.lineAt(sel.from).number;
  let endLine: number;

  if (sel.empty) {
    if (startLine >= state.doc.lines) return null;
    endLine = startLine + 1;
  } else {
    const endPos = state.doc.lineAt(sel.to).from === sel.to ? sel.to - 1 : sel.to;
    endLine = state.doc.lineAt(endPos).number;
    if (endLine === startLine) {
      if (startLine >= state.doc.lines) return null;
      endLine = startLine + 1;
    }
  }

  const firstText = state.doc.line(startLine).text;
  const firstIsComment = /^\s*%/.test(firstText);
  const parts: string[] = [firstText.replace(/[ \t]+$/, "")];

  for (let n = startLine + 1; n <= endLine; n++) {
    let nextText = state.doc.line(n).text.trim();
    if (!nextText) continue;
    if (firstIsComment && nextText.startsWith("%")) {
      nextText = nextText.replace(/^%+\s*/, "");
    }
    if (nextText) parts.push(nextText);
  }

  const joined = parts.join(" ");
  const from = state.doc.line(startLine).from;
  const to = state.doc.line(endLine).to;
  return {
    changes: { from, to, insert: joined },
    selection: { anchor: from + joined.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

/**
 * Duplicates the active selection inline immediately after it, or duplicates the current
 * line directly below when the selection is empty (preserving the cursor column).
 */
export function duplicateLineOrSelection(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;

  if (!sel.empty) {
    const selected = state.doc.sliceString(sel.from, sel.to);
    return {
      changes: { from: sel.to, to: sel.to, insert: selected },
      selection: { anchor: sel.to, head: sel.to + selected.length },
      scrollIntoView: true,
      userEvent: "input",
    };
  }

  const line = state.doc.lineAt(sel.head);
  const col = sel.head - line.from;
  const insert = `\n${line.text}`;
  return {
    changes: { from: line.to, to: line.to, insert },
    selection: { anchor: line.to + 1 + col },
    scrollIntoView: true,
    userEvent: "input",
  };
}

/**
 * Inserts a dated LaTeX `% TODO(YYYY-MM-DD): ` comment at the cursor, or wraps
 * the selected text as the TODO note body.
 */
export function insertTodoComment(
  state: EditorState,
  now: Date = new Date(),
): TransactionSpec | null {
  if (state.readOnly) return null;
  const year = now.getFullYear();
  const month = String(now.getMonth() + 1).padStart(2, "0");
  const day = String(now.getDate()).padStart(2, "0");
  const prefix = `% TODO(${year}-${month}-${day}): `;

  const sel = state.selection.main;
  const selected = sel.empty
    ? ""
    : state.doc.sliceString(sel.from, sel.to).replace(/\s+/g, " ").trim();
  const insert = `${prefix}${selected}`;
  return {
    changes: { from: sel.from, to: sel.to, insert },
    selection: { anchor: sel.from + insert.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

const TODO_MARKER_RE =
  /(?:(?<!\\)%[^\n]*?\b(?:TODO|FIXME|XXX|HACK)\b[^\n]*|\\todo(?:\[[^\]]*\])?\{[^{}]*\})/gi;

/**
 * Jumps to the next `% TODO` / `% FIXME` / `% XXX` / `\todo{...}` marker in the document
 * (wrapping around to the first marker), returning the 1-based index and total count.
 */
export function jumpNextTodo(
  state: EditorState,
): { spec: TransactionSpec; index: number; total: number } | null {
  const doc = state.doc.toString();
  TODO_MARKER_RE.lastIndex = 0;
  const hits: Array<{ from: number; to: number }> = [];
  let match: RegExpExecArray | null;
  while ((match = TODO_MARKER_RE.exec(doc)) !== null) {
    hits.push({ from: match.index, to: match.index + match[0].length });
  }
  if (hits.length === 0) return null;

  const head = state.selection.main.head;
  let nextIdx = hits.findIndex((h) => h.from > head);
  if (nextIdx === -1) nextIdx = 0;
  const target = hits[nextIdx]!;

  return {
    spec: {
      selection: { anchor: target.from, head: target.to },
      scrollIntoView: true,
      userEvent: "select",
    },
    index: nextIdx + 1,
    total: hits.length,
  };
}

/**
 * Removes duplicate lines within the active selection while preserving the order
 * of first occurrence.
 */
export function deduplicateSelectedLines(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  if (sel.empty) return null;

  const startLine = state.doc.lineAt(sel.from).number;
  const endPos = state.doc.lineAt(sel.to).from === sel.to ? sel.to - 1 : sel.to;
  const endLine = state.doc.lineAt(endPos).number;
  if (endLine <= startLine) return null;

  const seen = new Set<string>();
  const kept: string[] = [];
  for (let n = startLine; n <= endLine; n++) {
    const text = state.doc.line(n).text;
    if (!seen.has(text)) {
      seen.add(text);
      kept.push(text);
    }
  }

  if (kept.length === endLine - startLine + 1) return null;

  const from = state.doc.line(startLine).from;
  const to = state.doc.line(endLine).to;
  const insert = kept.join("\n");
  return {
    changes: { from, to, insert },
    selection: { anchor: from, head: from + insert.length },
    scrollIntoView: true,
    userEvent: "delete",
  };
}

/**
 * Collapses runs of two or more consecutive blank (or whitespace-only) lines into
 * a single blank line across the active selection, or the full document when empty.
 */
export function collapseBlankLines(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  let startLine: number;
  let endLine: number;

  if (sel.empty) {
    startLine = 1;
    endLine = state.doc.lines;
  } else {
    startLine = state.doc.lineAt(sel.from).number;
    const endPos = state.doc.lineAt(sel.to).from === sel.to ? sel.to - 1 : sel.to;
    endLine = state.doc.lineAt(endPos).number;
  }

  const from = state.doc.line(startLine).from;
  const to = state.doc.line(endLine).to;
  const original = state.doc.sliceString(from, to);

  const out: string[] = [];
  let prevBlank = false;
  for (let n = startLine; n <= endLine; n++) {
    const text = state.doc.line(n).text;
    const isBlank = /^[ \t]*$/.test(text);
    if (isBlank) {
      if (prevBlank) continue;
      out.push("");
      prevBlank = true;
    } else {
      out.push(text);
      prevBlank = false;
    }
  }

  const collapsed = out.join("\n");
  if (collapsed === original) return null;

  return {
    changes: { from, to, insert: collapsed },
    selection: sel.empty ? undefined : { anchor: from, head: from + collapsed.length },
    scrollIntoView: true,
    userEvent: "delete",
  };
}

const SECTION_HEADING_RE =
  /^[ \t]*\\(?:part|chapter|section|subsection|subsubsection|paragraph|subparagraph)\*?(?:\[[^\]]*\])?\{([^{}]*)\}/;

/**
 * Jumps to the next (`direction = 1`) or previous (`direction = -1`) LaTeX sectioning
 * command in the document (wrapping around), skipping commented lines.
 */
export function jumpLatexSection(
  state: EditorState,
  direction: 1 | -1,
): { spec: TransactionSpec; index: number; total: number; title: string } | null {
  const hits: Array<{ from: number; to: number; title: string }> = [];
  for (let n = 1; n <= state.doc.lines; n++) {
    const line = state.doc.line(n);
    const match = SECTION_HEADING_RE.exec(line.text);
    if (match) {
      hits.push({
        from: line.from + line.text.indexOf("\\"),
        to: line.to,
        title: match[1]!.trim(),
      });
    }
  }
  if (hits.length === 0) return null;

  const curLineFrom = state.doc.lineAt(state.selection.main.head).from;
  let targetIdx: number;
  if (direction === 1) {
    targetIdx = hits.findIndex((h) => h.from > curLineFrom);
    if (targetIdx === -1) targetIdx = 0;
  } else {
    targetIdx = -1;
    for (let i = hits.length - 1; i >= 0; i--) {
      if (hits[i]!.from < curLineFrom) {
        targetIdx = i;
        break;
      }
    }
    if (targetIdx === -1) targetIdx = hits.length - 1;
  }

  const target = hits[targetIdx]!;
  return {
    spec: {
      selection: { anchor: target.from, head: target.to },
      scrollIntoView: true,
      userEvent: "select",
    },
    index: targetIdx + 1,
    total: hits.length,
    title: target.title,
  };
}

const ABBREV_END_RE =
  /(?:^|[\s(])(?:e\.g|i\.e|et\s+al|fig|figs|eq|eqs|sec|secs|tab|ref|refs|dr|mr|mrs|ms|prof|vs|cf|etc|al|no|vol|pp|p|st|jr|sr)\.$/i;

/**
 * Splits a LaTeX prose paragraph into one sentence per line for cleaner Git diffs,
 * keeping inline `$...$` math, `{...}` arguments, and common abbreviations unbroken.
 */
export function splitProseSentences(text: string, indent = ""): string {
  const flat = text.replace(/\s+/g, " ").trim();
  if (!flat) return "";

  const sentences: string[] = [];
  let start = 0;
  let braceDepth = 0;
  let inMath = false;
  const n = flat.length;

  for (let i = 0; i < n; i++) {
    const ch = flat[i]!;
    if (ch === "\\" && i + 1 < n) {
      i++;
      continue;
    }
    if (ch === "$") {
      inMath = !inMath;
      continue;
    }
    if (ch === "{") {
      braceDepth++;
      continue;
    }
    if (ch === "}" && braceDepth > 0) {
      braceDepth--;
      continue;
    }

    if (braceDepth === 0 && !inMath && (ch === "." || ch === "!" || ch === "?")) {
      // Advance past closing quotes/parens right after terminal punctuation.
      let end = i + 1;
      while (end < n && (flat[end] === "'" || flat[end] === '"' || flat[end] === ")")) end++;
      if (end < n && flat[end] === " ") {
        const prefix = flat.slice(start, i + 1);
        if (ch === "." && ABBREV_END_RE.test(prefix)) {
          continue;
        }
        sentences.push(`${indent}${flat.slice(start, end).trim()}`);
        while (end < n && flat[end] === " ") end++;
        start = end;
        i = end - 1;
      }
    }
  }

  const tail = flat.slice(start).trim();
  if (tail) sentences.push(`${indent}${tail}`);
  return sentences.join("\n");
}

/**
 * Formats the selected lines (or current LaTeX prose paragraph) with one sentence per line.
 */
export function oneSentencePerLine(state: EditorState): TransactionSpec | null {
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
  const formatted = splitProseSentences(original, indent);
  if (!formatted || formatted === original) return null;

  return {
    changes: { from, to, insert: formatted },
    selection: { anchor: from, head: from + formatted.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

/**
 * Normalizes whitespace across the selection (or full document when empty): converts
 * leading tabs to two spaces, trims trailing spaces, and collapses multiple internal
 * spaces on non-table prose lines while preserving leading indentation.
 */
export function normalizeLatexWhitespace(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  const startLine = sel.empty ? 1 : state.doc.lineAt(sel.from).number;
  const endLine = sel.empty
    ? state.doc.lines
    : state.doc.lineAt(state.doc.lineAt(sel.to).from === sel.to ? sel.to - 1 : sel.to).number;

  const from = state.doc.line(startLine).from;
  const to = state.doc.line(endLine).to;
  const original = state.doc.sliceString(from, to);

  const out: string[] = [];
  for (let n = startLine; n <= endLine; n++) {
    const raw = state.doc.line(n).text.replace(/[ \t]+$/, "");
    const leadMatch = /^([ \t]*)(.*)$/.exec(raw);
    const indent = (leadMatch?.[1] ?? "").replace(/\t/g, "  ");
    let body = leadMatch?.[2] ?? "";
    // Preserve aligned table columns (&) and comment-only lines.
    if (body && !body.startsWith("%") && !body.includes("&")) {
      body = body.replace(/[ \t]{2,}/g, " ");
    }
    out.push(`${indent}${body}`);
  }

  const normalized = out.join("\n");
  if (normalized === original) return null;

  return {
    changes: { from, to, insert: normalized },
    selection: sel.empty ? undefined : { anchor: from, head: from + normalized.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

/**
 * Reverses the order of lines within the active selection.
 */
export function reverseSelectedLines(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  if (sel.empty) return null;

  const startLine = state.doc.lineAt(sel.from).number;
  const endPos = state.doc.lineAt(sel.to).from === sel.to ? sel.to - 1 : sel.to;
  const endLine = state.doc.lineAt(endPos).number;
  if (endLine <= startLine) return null;

  const lines: string[] = [];
  for (let n = startLine; n <= endLine; n++) {
    lines.push(state.doc.line(n).text);
  }
  const reversed = [...lines].reverse().join("\n");
  const from = state.doc.line(startLine).from;
  const to = state.doc.line(endLine).to;
  if (reversed === state.doc.sliceString(from, to)) return null;

  return {
    changes: { from, to, insert: reversed },
    selection: { anchor: from, head: from + reversed.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

function splitUnescapedComment(line: string): [string, string] {
  for (let i = 0; i < line.length; i++) {
    if (line[i] === "\\") {
      i++;
      continue;
    }
    if (line[i] === "%") {
      return [line.slice(0, i), line.slice(i)];
    }
  }
  return [line, ""];
}

function transformOutsideVerbatim(text: string, fn: (codePart: string) => string): string {
  const lines = text.split("\n");
  let rawEnv: string | null = null;
  return lines
    .map((line) => {
      if (rawEnv) {
        if (new RegExp(`\\\\end\\{${rawEnv}\\*?\\}`).test(line)) rawEnv = null;
        return line;
      }
      const beginRaw = /\\begin\{(verbatim|lstlisting|minted)\*?\}/.exec(line);
      if (beginRaw) {
        rawEnv = beginRaw[1]!;
        if (new RegExp(`\\\\end\\{${rawEnv}\\*?\\}`).test(line)) rawEnv = null;
        return line;
      }
      const [code, comment] = splitUnescapedComment(line);
      return `${fn(code)}${comment}`;
    })
    .join("\n");
}

const NBSP_TARGET_RE =
  /([^\s~\\])[ \t]+(\\(?:ref|eqref|cref|Cref|autoref|pageref|nameref|vref|cite|citep|citet|parencite|textcite|autocite)\b)/g;

/**
 * Replaces regular spaces immediately before `\ref`/`\cite` commands with LaTeX
 * non-breaking spaces (`~`), skipping `%` comments and `verbatim`/`lstlisting`/`minted`.
 */
export function addNonBreakingSpacesText(text: string): string {
  return transformOutsideVerbatim(text, (code) => code.replace(NBSP_TARGET_RE, "$1~$2"));
}

/**
 * Inserts non-breaking spaces (`~`) before `\ref` and `\cite` commands in the active
 * selection (or full document when empty).
 */
export function addNonBreakingSpaces(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  const from = sel.empty ? 0 : sel.from;
  const to = sel.empty ? state.doc.length : sel.to;
  const original = state.doc.sliceString(from, to);
  const updated = addNonBreakingSpacesText(original);
  if (updated === original) return null;
  return {
    changes: { from, to, insert: updated },
    selection: sel.empty ? undefined : { anchor: from, head: from + updated.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

/**
 * Converts straight hyphens in prose to LaTeX typographic dashes (` - ` → ` --- ` and
 * numeric ranges like `10-20` → `10--20`), leaving inline math `$...$`, command
 * arguments `{...}`, `%` comments, and verbatim environments untouched.
 */
export function convertTypographicDashesText(text: string): string {
  return transformOutsideVerbatim(text, (code) =>
    code
      .split(/((?<!\\)\$[^$\n]+\$|\\[a-zA-Z@]+\*?\{[^{}]*\})/g)
      .map((seg, idx) => {
        if (idx % 2 === 1) return seg;
        return seg.replace(/ - /g, " --- ").replace(/(?<![-\d])(\d+)-(\d+)(?![-\d])/g, "$1--$2");
      })
      .join(""),
  );
}

/**
 * Converts straight hyphens to typographic LaTeX dashes (`--` / `---`) in the active
 * selection (or full document when empty).
 */
export function convertTypographicDashes(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  const from = sel.empty ? 0 : sel.from;
  const to = sel.empty ? state.doc.length : sel.to;
  const original = state.doc.sliceString(from, to);
  const updated = convertTypographicDashesText(original);
  if (updated === original) return null;
  return {
    changes: { from, to, insert: updated },
    selection: sel.empty ? undefined : { anchor: from, head: from + updated.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

const ITEM_PREFIX_RE = /^([ \t]*)\\item(?:\[[^\]]*\])?(?:[ \t]+|$)/;

/**
 * Toggles a leading `\item ` prefix on every non-empty line in the active selection
 * (or the current line when empty), preserving each line's indentation. If all
 * non-empty lines already start with `\item`, removes the prefix instead.
 */
export function toggleItemPrefix(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  let startLine: number;
  let endLine: number;

  if (sel.empty) {
    startLine = state.doc.lineAt(sel.head).number;
    endLine = startLine;
  } else {
    startLine = state.doc.lineAt(sel.from).number;
    const endPos = state.doc.lineAt(sel.to).from === sel.to ? sel.to - 1 : sel.to;
    endLine = state.doc.lineAt(endPos).number;
  }

  const lines: string[] = [];
  for (let n = startLine; n <= endLine; n++) {
    lines.push(state.doc.line(n).text);
  }

  const nonEmpty = lines.filter((line) => line.trim().length > 0);
  if (nonEmpty.length === 0) {
    if (!sel.empty) return null;
    const indent = lines[0]!;
    const from = state.doc.line(startLine).from;
    const to = state.doc.line(endLine).to;
    const insert = `${indent}\\item `;
    return {
      changes: { from, to, insert },
      selection: { anchor: from + insert.length },
      scrollIntoView: true,
      userEvent: "input",
    };
  }

  const allHaveItem = nonEmpty.every((line) => ITEM_PREFIX_RE.test(line));
  const updatedLines = lines.map((line) => {
    if (line.trim().length === 0) return line;
    if (allHaveItem) {
      return line.replace(/^([ \t]*)\\item(?:\[[^\]]*\])?[ \t]*/, "$1");
    }
    return ITEM_PREFIX_RE.test(line) ? line : line.replace(/^([ \t]*)/, "$1\\item ");
  });

  const from = state.doc.line(startLine).from;
  const to = state.doc.line(endLine).to;
  const insert = updatedLines.join("\n");
  if (insert === state.doc.sliceString(from, to)) return null;

  return {
    changes: { from, to, insert },
    selection: sel.empty
      ? { anchor: from + insert.length }
      : { anchor: from, head: from + insert.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

const OUTLINE_HEADING_RE =
  /^[ \t]*\\(part|chapter|section|subsection|subsubsection|paragraph|subparagraph)\*?(?:\[[^\]]*\])?\{([^{}]*)\}/;

const OUTLINE_LEVELS: Record<string, number> = {
  part: 0,
  chapter: 1,
  section: 2,
  subsection: 3,
  subsubsection: 4,
  paragraph: 5,
  subparagraph: 6,
};

/**
 * Extracts all non-commented LaTeX sectioning headings from the document and formats
 * them as a nested Markdown bullet list relative to the shallowest heading level.
 */
export function extractDocumentOutlineMarkdown(
  state: EditorState,
): { markdown: string; count: number } | null {
  const items: Array<{ level: number; title: string }> = [];
  let rawEnv: string | null = null;

  for (let n = 1; n <= state.doc.lines; n++) {
    const text = state.doc.line(n).text;
    if (rawEnv) {
      if (new RegExp(`\\\\end\\{${rawEnv}\\*?\\}`).test(text)) rawEnv = null;
      continue;
    }
    const beginRaw = /\\begin\{(verbatim|lstlisting|minted)\*?\}/.exec(text);
    if (beginRaw) {
      rawEnv = beginRaw[1]!;
      if (new RegExp(`\\\\end\\{${rawEnv}\\*?\\}`).test(text)) rawEnv = null;
      continue;
    }

    const match = OUTLINE_HEADING_RE.exec(text);
    if (!match) continue;
    const level = OUTLINE_LEVELS[match[1]!] ?? 2;
    const title = match[2]!.trim() || "(untitled)";
    items.push({ level, title });
  }

  if (items.length === 0) return null;
  const minLevel = Math.min(...items.map((item) => item.level));
  const markdown = items
    .map((item) => `${"  ".repeat(item.level - minLevel)}- ${item.title}`)
    .join("\n");

  return { markdown, count: items.length };
}

const FLOAT_PLACEMENT_CYCLE = ["htbp", "t", "b", "p", "H"] as const;
const FLOAT_BEGIN_RE = /\\begin\{(figure|table)\*?\}(\[[^\]]*\])?/;
const FLOAT_END_RE = /\\end\{(figure|table)\*?\}/;

/**
 * Cycles the float placement option (`[htbp]` → `[t]` → `[b]` → `[p]` → `[H]`)
 * on the enclosing `\begin{figure}` or `\begin{table}` environment (adding `[htbp]`
 * when omitted).
 */
export function cycleFloatPlacement(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const curLineNum = state.doc.lineAt(state.selection.main.head).number;

  let depth = 0;
  let targetLineNum = -1;
  for (let n = curLineNum; n >= 1; n--) {
    const text = state.doc.line(n).text;
    if (/^\s*%/.test(text)) continue;
    if (n < curLineNum && FLOAT_END_RE.test(text)) {
      depth++;
      continue;
    }
    if (FLOAT_BEGIN_RE.test(text)) {
      if (depth === 0) {
        targetLineNum = n;
        break;
      }
      depth--;
    }
  }

  if (targetLineNum === -1) return null;
  const line = state.doc.line(targetLineNum);
  const match = FLOAT_BEGIN_RE.exec(line.text);
  if (!match) return null;

  const currentOpt = match[2];
  const currentSpec = currentOpt ? currentOpt.slice(1, -1).trim() : "";
  const idx = FLOAT_PLACEMENT_CYCLE.indexOf(currentSpec as (typeof FLOAT_PLACEMENT_CYCLE)[number]);
  const nextSpec =
    idx === -1
      ? FLOAT_PLACEMENT_CYCLE[0]
      : FLOAT_PLACEMENT_CYCLE[(idx + 1) % FLOAT_PLACEMENT_CYCLE.length]!;

  const matchStart = line.from + match.index;
  const envPrefixLen = match[0].length - (currentOpt?.length ?? 0);
  const from = matchStart + envPrefixLen;
  const to = matchStart + match[0].length;
  const insert = `[${nextSpec}]`;

  return {
    changes: { from, to, insert },
    selection: { anchor: from + insert.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

/**
 * Removes duplicate `\usepackage` lines in the LaTeX preamble (before `\begin{document}`),
 * keeping the first occurrence of each package.
 */
export function deduplicateUsepackages(
  state: EditorState,
): { spec: TransactionSpec; removed: number } | null {
  if (state.readOnly) return null;
  const docText = state.doc.toString();
  const beginDocIdx = docText.indexOf("\\begin{document}");
  const limitLine = beginDocIdx === -1 ? state.doc.lines : state.doc.lineAt(beginDocIdx).number - 1;
  if (limitLine < 1) return null;

  const seen = new Set<string>();
  const kept: string[] = [];
  let removed = 0;

  for (let n = 1; n <= limitLine; n++) {
    const text = state.doc.line(n).text;
    const match = USEPACKAGE_LINE_RE.exec(text);
    if (match) {
      const pkgs = match[1]!
        .split(",")
        .map((p) => p.trim().toLowerCase())
        .filter(Boolean);
      if (pkgs.length === 1) {
        const pkg = pkgs[0]!;
        if (seen.has(pkg)) {
          removed++;
          continue;
        }
        seen.add(pkg);
      } else {
        for (const pkg of pkgs) seen.add(pkg);
      }
    }
    kept.push(text);
  }

  if (removed === 0) return null;
  const from = state.doc.line(1).from;
  const to = state.doc.line(limitLine).to;
  return {
    spec: {
      changes: { from, to, insert: kept.join("\n") },
      userEvent: "delete",
    },
    removed,
  };
}

/**
 * Wraps selected non-empty lines into a `\begin{cases} … \end{cases}` piecewise block
 * (preserving existing `&` alignments), or inserts a two-branch `cases` template when empty.
 */
export function insertCasesEnvironment(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;

  if (sel.empty) {
    const line = state.doc.lineAt(sel.head);
    const indent = /^([ \t]*)/.exec(line.text)?.[1] ?? "";
    const insert = [
      "\\begin{cases}",
      `${indent}  x & \\text{if } x \\ge 0 \\\\`,
      `${indent}  -x & \\text{otherwise}`,
      `${indent}\\end{cases}`,
    ].join("\n");
    return {
      changes: { from: sel.from, to: sel.to, insert },
      selection: { anchor: sel.from + "\\begin{cases}\n".length + indent.length + 2 },
      scrollIntoView: true,
      userEvent: "input",
    };
  }

  const startLine = state.doc.lineAt(sel.from).number;
  const endPos = state.doc.lineAt(sel.to).from === sel.to ? sel.to - 1 : sel.to;
  const endLine = state.doc.lineAt(endPos).number;
  const indent = /^([ \t]*)/.exec(state.doc.line(startLine).text)?.[1] ?? "";

  const entries: string[] = [];
  for (let n = startLine; n <= endLine; n++) {
    const trimmed = state.doc.line(n).text.trim().replace(/\\\\$/, "").trim();
    if (trimmed) entries.push(trimmed);
  }
  if (entries.length === 0) return null;

  const body = entries.map((entry, idx) => {
    const isLast = idx === entries.length - 1;
    const aligned = entry.includes("&")
      ? entry
      : isLast && entries.length > 1
        ? `${entry} & \\text{otherwise}`
        : `${entry} & \\text{if } \\dots`;
    return `${indent}  ${aligned}${isLast ? "" : " \\\\"}`;
  });

  const insert = [`${indent}\\begin{cases}`, ...body, `${indent}\\end{cases}`].join("\n");
  const from = state.doc.line(startLine).from;
  const to = state.doc.line(endLine).to;
  return {
    changes: { from, to, insert },
    selection: { anchor: from, head: from + insert.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

const LIST_ENV_BEGIN_RE = /^[ \t]*\\begin\{(itemize|enumerate|description)\*?\}/;
const LIST_ENV_END_RE = /^[ \t]*\\end\{(itemize|enumerate|description)\*?\}/;
const LIST_ITEM_START_RE = /^[ \t]*\\item(?:\[[^\]]*\])?(?:[ \t]+|$)/;

/**
 * Sorts `\item` blocks (including multi-line items) inside the enclosing `itemize`,
 * `enumerate`, or `description` list alphabetically (natural case-insensitive),
 * toggling ascending/descending order when invoked repeatedly.
 */
export function sortLatexListItems(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const curLineNum = state.doc.lineAt(state.selection.main.head).number;

  // Find innermost enclosing list \begin{...}
  let depth = 0;
  let openLineNum = -1;
  let envName = "";
  for (let n = curLineNum; n >= 1; n--) {
    const text = state.doc.line(n).text;
    if (n < curLineNum && LIST_ENV_END_RE.test(text)) {
      depth++;
      continue;
    }
    const m = LIST_ENV_BEGIN_RE.exec(text);
    if (m) {
      if (depth === 0) {
        openLineNum = n;
        envName = m[1]!;
        break;
      }
      depth--;
    }
  }
  if (openLineNum === -1) return null;

  // Find matching \end{envName}
  let closeLineNum = -1;
  let nest = 0;
  for (let n = openLineNum + 1; n <= state.doc.lines; n++) {
    const text = state.doc.line(n).text;
    const b = LIST_ENV_BEGIN_RE.exec(text);
    if (b && b[1] === envName) {
      nest++;
      continue;
    }
    const e = LIST_ENV_END_RE.exec(text);
    if (e && e[1] === envName) {
      if (nest === 0) {
        closeLineNum = n;
        break;
      }
      nest--;
    }
  }
  if (closeLineNum === -1 || closeLineNum - openLineNum < 3) return null;

  // Group top-level \item blocks inside [openLineNum + 1, closeLineNum - 1].
  const items: Array<{ startLine: number; endLine: number; text: string; key: string }> = [];
  let subDepth = 0;
  for (let n = openLineNum + 1; n < closeLineNum; n++) {
    const text = state.doc.line(n).text;
    if (LIST_ENV_BEGIN_RE.test(text)) {
      subDepth++;
    } else if (LIST_ENV_END_RE.test(text) && subDepth > 0) {
      subDepth--;
    }

    if (subDepth === 0 && LIST_ITEM_START_RE.test(text)) {
      const key = text.replace(/^[ \t]*\\item(?:\[([^\]]*)\])?[ \t]*/, "$1 ").trim();
      items.push({ startLine: n, endLine: n, text, key });
    } else if (items.length > 0) {
      const last = items[items.length - 1]!;
      last.endLine = n;
      last.text += `\n${text}`;
    }
  }

  if (items.length < 2) return null;

  const asc = [...items].sort((a, b) =>
    a.key.localeCompare(b.key, undefined, { numeric: true, sensitivity: "base" }),
  );
  const alreadyAsc = asc.every((item, i) => item.text === items[i]!.text);
  const sorted = alreadyAsc ? [...asc].reverse() : asc;
  if (sorted.every((item, i) => item.text === items[i]!.text)) return null;

  const from = state.doc.line(items[0]!.startLine).from;
  const to = state.doc.line(items[items.length - 1]!.endLine).to;
  const insert = sorted.map((item) => item.text).join("\n");

  return {
    changes: { from, to, insert },
    userEvent: "input",
  };
}

const THEOREM_ENV_CYCLE = [
  "theorem",
  "lemma",
  "proposition",
  "corollary",
  "definition",
  "remark",
  "example",
  "proof",
] as const;

const THEOREM_BEGIN_RE =
  /\\begin\{(theorem|lemma|proposition|corollary|definition|remark|example|proof)(\*?)\}/;
const THEOREM_END_RE =
  /\\end\{(theorem|lemma|proposition|corollary|definition|remark|example|proof)(\*?)\}/;

/**
 * Cycles an enclosing theorem-like environment (`theorem` → `lemma` → `proposition` →
 * `corollary` → `definition` → `remark` → `example` → `proof` → `theorem`, preserving `*`),
 * or wraps the active selection (or inserts at cursor) in `\begin{theorem} … \end{theorem}`.
 */
export function cycleTheoremEnvironment(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  const curLineNum = state.doc.lineAt(sel.head).number;

  // Check if cursor is inside a theorem-like environment.
  let depth = 0;
  let openLineNum = -1;
  let openMatch: RegExpExecArray | null = null;
  for (let n = curLineNum; n >= 1; n--) {
    const text = state.doc.line(n).text;
    if (/^\s*%/.test(text)) continue;
    if (n < curLineNum && THEOREM_END_RE.test(text)) {
      depth++;
      continue;
    }
    const m = THEOREM_BEGIN_RE.exec(text);
    if (m) {
      if (depth === 0) {
        openLineNum = n;
        openMatch = m;
        break;
      }
      depth--;
    }
  }

  if (openLineNum !== -1 && openMatch) {
    const baseName = openMatch[1]! as (typeof THEOREM_ENV_CYCLE)[number];
    const star = openMatch[2] ?? "";
    const fullOld = `${baseName}${star}`;
    let closeLineNum = -1;
    let closeMatch: RegExpExecArray | null = null;
    let nest = 0;

    for (let n = openLineNum + 1; n <= state.doc.lines; n++) {
      const text = state.doc.line(n).text;
      if (/^\s*%/.test(text)) continue;
      const b = THEOREM_BEGIN_RE.exec(text);
      if (b && `${b[1]!}${b[2] ?? ""}` === fullOld) {
        nest++;
        continue;
      }
      const e = THEOREM_END_RE.exec(text);
      if (e && `${e[1]!}${e[2] ?? ""}` === fullOld) {
        if (nest === 0) {
          closeLineNum = n;
          closeMatch = e;
          break;
        }
        nest--;
      }
    }

    if (closeLineNum !== -1 && closeMatch) {
      const idx = THEOREM_ENV_CYCLE.indexOf(baseName);
      const nextBase = THEOREM_ENV_CYCLE[(idx + 1) % THEOREM_ENV_CYCLE.length]!;
      const nextStar = nextBase === "proof" ? "" : star;
      const openLine = state.doc.line(openLineNum);
      const closeLine = state.doc.line(closeLineNum);
      const openFrom = openLine.from + openMatch.index + "\\begin{".length;
      const openTo = openFrom + fullOld.length;
      const closeFrom = closeLine.from + closeMatch.index + "\\end{".length;
      const closeTo = closeFrom + fullOld.length;
      const nextFull = `${nextBase}${nextStar}`;
      return {
        changes: [
          { from: openFrom, to: openTo, insert: nextFull },
          { from: closeFrom, to: closeTo, insert: nextFull },
        ],
        userEvent: "input",
      };
    }
  }

  const line = state.doc.lineAt(sel.from);
  const indent = /^([ \t]*)/.exec(line.text)?.[1] ?? "";
  if (sel.empty) {
    const insert = `\\begin{theorem}\n${indent}  \n${indent}\\end{theorem}`;
    return {
      changes: { from: sel.from, to: sel.to, insert },
      selection: { anchor: sel.from + "\\begin{theorem}\n".length + indent.length + 2 },
      scrollIntoView: true,
      userEvent: "input",
    };
  }

  const selected = state.doc.sliceString(sel.from, sel.to);
  const indented = selected
    .split("\n")
    .map((l) => (l.trim() ? `${indent}  ${l.trimStart()}` : l))
    .join("\n");
  const insert = `${indent}\\begin{theorem}\n${indented}\n${indent}\\end{theorem}`;
  const from = state.doc.lineAt(sel.from).from;
  const endPos = state.doc.lineAt(sel.to).from === sel.to ? sel.to - 1 : sel.to;
  const to = state.doc.lineAt(endPos).to;
  return {
    changes: { from, to, insert },
    selection: { anchor: from, head: from + insert.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

const LABEL_EXTRACT_RE = /\\label\{([^{}]+)\}/g;

/**
 * Extracts all unique `\label{…}` keys in the document (skipping `%` comments),
 * sorted alphabetically.
 */
export function extractUniqueLabels(state: EditorState): { labels: string[]; text: string } | null {
  const seen = new Map<string, string>();
  for (let n = 1; n <= state.doc.lines; n++) {
    const [code] = splitUnescapedComment(state.doc.line(n).text);
    LABEL_EXTRACT_RE.lastIndex = 0;
    let match: RegExpExecArray | null;
    while ((match = LABEL_EXTRACT_RE.exec(code)) !== null) {
      const key = match[1]!.trim();
      if (key && !seen.has(key)) {
        seen.set(key, key);
      }
    }
  }
  if (seen.size === 0) return null;
  const labels = [...seen.values()].sort((a, b) =>
    a.localeCompare(b, undefined, { numeric: true, sensitivity: "base" }),
  );
  return { labels, text: labels.join(", ") };
}

/**
 * Toggles `\centering` inside the enclosing `figure` or `table` float environment
 * (inserting `  \centering` right after `\begin{...}` if absent, or removing the
 * `\centering` line if already present).
 */
export function toggleFloatCentering(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const curLineNum = state.doc.lineAt(state.selection.main.head).number;

  let depth = 0;
  let openLineNum = -1;
  for (let n = curLineNum; n >= 1; n--) {
    const text = state.doc.line(n).text;
    if (/^\s*%/.test(text)) continue;
    if (n < curLineNum && FLOAT_END_RE.test(text)) {
      depth++;
      continue;
    }
    if (FLOAT_BEGIN_RE.test(text)) {
      if (depth === 0) {
        openLineNum = n;
        break;
      }
      depth--;
    }
  }
  if (openLineNum === -1) return null;

  let closeLineNum = -1;
  let nest = 0;
  for (let n = openLineNum + 1; n <= state.doc.lines; n++) {
    const text = state.doc.line(n).text;
    if (/^\s*%/.test(text)) continue;
    if (FLOAT_BEGIN_RE.test(text)) {
      nest++;
      continue;
    }
    if (FLOAT_END_RE.test(text)) {
      if (nest === 0) {
        closeLineNum = n;
        break;
      }
      nest--;
    }
  }
  if (closeLineNum === -1) return null;

  for (let n = openLineNum + 1; n < closeLineNum; n++) {
    const line = state.doc.line(n);
    if (/^[ \t]*\\centering\s*(?:%.*)?$/.test(line.text)) {
      const from = line.from;
      const to = n < state.doc.lines ? line.to + 1 : line.to;
      return {
        changes: { from, to, insert: "" },
        scrollIntoView: true,
        userEvent: "delete",
      };
    }
  }

  const openLine = state.doc.line(openLineNum);
  const indent = /^([ \t]*)/.exec(openLine.text)?.[1] ?? "";
  const insert = `\n${indent}  \\centering`;
  return {
    changes: { from: openLine.to, to: openLine.to, insert },
    selection: { anchor: openLine.to + insert.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

const LIST_ENV_CYCLE = ["itemize", "enumerate", "description"] as const;
const LIST_BEGIN_RE = /\\begin\{(itemize|enumerate|description)\}/;
const LIST_END_RE = /\\end\{(itemize|enumerate|description)\}/;

/**
 * Cycles the enclosing LaTeX list environment at the cursor:
 * `itemize` → `enumerate` → `description` → `itemize`.
 */
export function cycleListEnvironment(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const curLineNum = state.doc.lineAt(state.selection.main.head).number;

  let depth = 0;
  let openLineNum = -1;
  let openMatch: RegExpExecArray | null = null;
  for (let n = curLineNum; n >= 1; n--) {
    const text = state.doc.line(n).text;
    if (/^\s*%/.test(text)) continue;
    if (n < curLineNum && LIST_END_RE.test(text)) {
      depth++;
      continue;
    }
    const m = LIST_BEGIN_RE.exec(text);
    if (m) {
      if (depth === 0) {
        openLineNum = n;
        openMatch = m;
        break;
      }
      depth--;
    }
  }
  if (openLineNum === -1 || !openMatch) return null;

  const currentEnv = openMatch[1]! as (typeof LIST_ENV_CYCLE)[number];
  let closeLineNum = -1;
  let closeMatch: RegExpExecArray | null = null;
  let nest = 0;
  for (let n = openLineNum + 1; n <= state.doc.lines; n++) {
    const text = state.doc.line(n).text;
    if (/^\s*%/.test(text)) continue;
    const b = LIST_BEGIN_RE.exec(text);
    if (b && b[1] === currentEnv) {
      nest++;
      continue;
    }
    const e = LIST_END_RE.exec(text);
    if (e && e[1] === currentEnv) {
      if (nest === 0) {
        closeLineNum = n;
        closeMatch = e;
        break;
      }
      nest--;
    }
  }
  if (closeLineNum === -1 || !closeMatch) return null;

  const idx = LIST_ENV_CYCLE.indexOf(currentEnv);
  const nextEnv = LIST_ENV_CYCLE[(idx + 1) % LIST_ENV_CYCLE.length]!;
  const openLine = state.doc.line(openLineNum);
  const closeLine = state.doc.line(closeLineNum);
  const openFrom = openLine.from + openMatch.index + "\\begin{".length;
  const openTo = openFrom + currentEnv.length;
  const closeFrom = closeLine.from + closeMatch.index + "\\end{".length;
  const closeTo = closeFrom + currentEnv.length;

  return {
    changes: [
      { from: openFrom, to: openTo, insert: nextEnv },
      { from: closeFrom, to: closeTo, insert: nextEnv },
    ],
    userEvent: "input",
  };
}

const ANY_ENV_BEGIN_RE = /^[ \t]*(?:%[ \t]*)?\\begin\{([^{}]+)\}/;
const ANY_ENV_END_RE = /^[ \t]*(?:%[ \t]*)?\\end\{([^{}]+)\}/;

/**
 * Toggles `% ` line comments across the entire enclosing LaTeX `\begin{…} … \end{…}`
 * environment at the cursor (skipping `document`), allowing quick block commenting/uncommenting.
 */
export function toggleCommentEnvironment(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const curLineNum = state.doc.lineAt(state.selection.main.head).number;

  const endStack: string[] = [];
  let openLineNum = -1;
  let envName = "";
  for (let n = curLineNum; n >= 1; n--) {
    const text = state.doc.line(n).text;
    const endMatch = n < curLineNum ? ANY_ENV_END_RE.exec(text) : null;
    if (endMatch) {
      endStack.push(endMatch[1]!);
      continue;
    }
    const beginMatch = ANY_ENV_BEGIN_RE.exec(text);
    if (beginMatch) {
      const name = beginMatch[1]!;
      if (endStack.length > 0 && endStack[endStack.length - 1] === name) {
        endStack.pop();
        continue;
      }
      if (name === "document") return null;
      openLineNum = n;
      envName = name;
      break;
    }
  }
  if (openLineNum === -1 || !envName) return null;

  let closeLineNum = -1;
  let nest = 0;
  for (let n = openLineNum + 1; n <= state.doc.lines; n++) {
    const text = state.doc.line(n).text;
    const b = ANY_ENV_BEGIN_RE.exec(text);
    if (b && b[1] === envName) {
      nest++;
      continue;
    }
    const e = ANY_ENV_END_RE.exec(text);
    if (e && e[1] === envName) {
      if (nest === 0) {
        closeLineNum = n;
        break;
      }
      nest--;
    }
  }
  if (closeLineNum === -1) return null;

  const lines: string[] = [];
  for (let n = openLineNum; n <= closeLineNum; n++) {
    lines.push(state.doc.line(n).text);
  }
  const allCommented = lines.every((l) => l.trim() === "" || /^[ \t]*%/.test(l));
  const transformed = lines.map((l) => {
    if (l.trim() === "") return l;
    if (allCommented) {
      return l.replace(/^([ \t]*)% ?/, "$1");
    }
    return l.replace(/^([ \t]*)/, "$1% ");
  });

  const from = state.doc.line(openLineNum).from;
  const to = state.doc.line(closeLineNum).to;
  return {
    changes: { from, to, insert: transformed.join("\n") },
    scrollIntoView: true,
    userEvent: "input",
  };
}
