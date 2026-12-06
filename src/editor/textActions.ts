import type { ChangeSpec, EditorState, TransactionSpec } from "@codemirror/state";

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
