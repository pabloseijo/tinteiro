import type { EditorView, KeyBinding } from "@codemirror/view";

export type FormatAction =
  | "bold"
  | "italic"
  | "code"
  | "section"
  | "subsection"
  | "inlineMath"
  | "displayMath"
  | "itemize"
  | "enumerate"
  | "comment"
  | "cite"
  | "ref";

/**
 * Wraps the current selection in `prefix` + selection + `suffix`, or unwraps it
 * if the selection is already surrounded by `prefix` and `suffix`.
 */
export function wrapSelection(view: EditorView, prefix: string, suffix: string): boolean {
  if (view.state.readOnly) return false;
  const { from, to } = view.state.selection.main;
  const doc = view.state.doc;
  const selected = doc.sliceString(from, to);

  // Toggle off if already wrapped immediately outside the selection.
  const beforeFrom = Math.max(0, from - prefix.length);
  const afterTo = Math.min(doc.length, to + suffix.length);
  if (
    from >= prefix.length &&
    afterTo - to === suffix.length &&
    doc.sliceString(beforeFrom, from) === prefix &&
    doc.sliceString(to, afterTo) === suffix
  ) {
    view.dispatch({
      changes: { from: beforeFrom, to: afterTo, insert: selected },
      selection: { anchor: beforeFrom, head: beforeFrom + selected.length },
    });
    view.focus();
    return true;
  }

  // Toggle off if the selection itself includes prefix + inner + suffix.
  if (
    selected.length >= prefix.length + suffix.length &&
    selected.startsWith(prefix) &&
    selected.endsWith(suffix)
  ) {
    const inner = selected.slice(prefix.length, selected.length - suffix.length);
    view.dispatch({
      changes: { from, to, insert: inner },
      selection: { anchor: from, head: from + inner.length },
    });
    view.focus();
    return true;
  }

  const insert = `${prefix}${selected}${suffix}`;
  view.dispatch({
    changes: { from, to, insert },
    selection: {
      anchor: from + prefix.length,
      head: from + prefix.length + selected.length,
    },
  });
  view.focus();
  return true;
}

/** Toggles `% ` line comments across all lines intersecting the main selection. */
export function toggleLatexComment(view: EditorView): boolean {
  if (view.state.readOnly) return false;
  const { from, to } = view.state.selection.main;
  const doc = view.state.doc;
  const startLine = doc.lineAt(from).number;
  const endLine = doc.lineAt(to > from && doc.lineAt(to).from === to ? to - 1 : to).number;

  const lines = [];
  for (let n = startLine; n <= endLine; n++) lines.push(doc.line(n));

  const nonEmpty = lines.filter((line) => line.text.trim().length > 0);
  const allCommented = nonEmpty.length > 0 && nonEmpty.every((line) => /^\s*%/.test(line.text));

  const changes = lines.map((line) => {
    if (allCommented) {
      const match = /^(\s*)% ?/.exec(line.text);
      if (!match) return { from: line.from, to: line.from, insert: "" };
      const indent = match[1] ?? "";
      return { from: line.from + indent.length, to: line.from + match[0].length, insert: "" };
    }
    return { from: line.from, to: line.from, insert: "% " };
  });

  view.dispatch({ changes });
  view.focus();
  return true;
}

/** Inserts or wraps selected lines in an `itemize` or `enumerate` environment. */
export function insertList(view: EditorView, env: "itemize" | "enumerate"): boolean {
  if (view.state.readOnly) return false;
  const { from, to } = view.state.selection.main;
  const selected = view.state.doc.sliceString(from, to);
  const rawLines = selected
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter(Boolean);

  const items = rawLines.length
    ? rawLines.map((line) => `  \\item ${line}`).join("\n")
    : "  \\item ";
  const block = `\\begin{${env}}\n${items}\n\\end{${env}}`;
  const cursorOffset = rawLines.length ? block.length : `\\begin{${env}}\n  \\item `.length;

  view.dispatch({
    changes: { from, to, insert: block },
    selection: { anchor: from + cursorOffset },
  });
  view.focus();
  return true;
}

export function applyFormat(view: EditorView, action: FormatAction): boolean {
  switch (action) {
    case "bold":
      return wrapSelection(view, "\\textbf{", "}");
    case "italic":
      return wrapSelection(view, "\\emph{", "}");
    case "code":
      return wrapSelection(view, "\\texttt{", "}");
    case "section":
      return wrapSelection(view, "\\section{", "}");
    case "subsection":
      return wrapSelection(view, "\\subsection{", "}");
    case "inlineMath":
      return wrapSelection(view, "$", "$");
    case "displayMath":
      return wrapSelection(view, "\\[\n  ", "\n\\]");
    case "itemize":
      return insertList(view, "itemize");
    case "enumerate":
      return insertList(view, "enumerate");
    case "comment":
      return toggleLatexComment(view);
    case "cite":
      return wrapSelection(view, "\\cite{", "}");
    case "ref":
      return wrapSelection(view, "\\ref{", "}");
  }
}

/** Standard Overleaf-style keyboard shortcuts for LaTeX buffers. */
export const latexFormattingKeymap: readonly KeyBinding[] = [
  { key: "Mod-b", run: (view) => applyFormat(view, "bold") },
  { key: "Mod-i", run: (view) => applyFormat(view, "italic") },
  { key: "Mod-e", run: (view) => applyFormat(view, "code") },
  { key: "Mod-/", run: (view) => applyFormat(view, "comment") },
];
