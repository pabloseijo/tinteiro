import type { EditorState, TransactionSpec } from "@codemirror/state";

const LABEL_OR_REF_RE =
  /\\(?:label|ref|eqref|pageref|autoref|nameref|vref|Vref|cref|Cref|cpageref|Cpageref)\*?\s*\{([^{}]+)\}/g;

interface LabelOccurrence {
  key: string;
  from: number;
  to: number;
}

function isCommentedOut(doc: string, index: number): boolean {
  const lineStart = doc.lastIndexOf("\n", index - 1) + 1;
  for (let i = lineStart; i < index; i++) {
    if (doc[i] === "\\") {
      i++;
      continue;
    }
    if (doc[i] === "%") return true;
  }
  return false;
}

function scanLabelOccurrences(doc: string): LabelOccurrence[] {
  LABEL_OR_REF_RE.lastIndex = 0;
  const results: LabelOccurrence[] = [];
  let match: RegExpExecArray | null;
  while ((match = LABEL_OR_REF_RE.exec(doc)) !== null) {
    if (isCommentedOut(doc, match.index)) continue;
    const rawArg = match[1]!;
    const argStart = match.index + match[0].indexOf("{") + 1;
    let offset = 0;
    for (const part of rawArg.split(",")) {
      const lead = part.length - part.trimStart().length;
      const key = part.trim();
      if (key.length > 0) {
        const from = argStart + offset + lead;
        results.push({ key, from, to: from + key.length });
      }
      offset += part.length + 1;
    }
  }
  return results;
}

/**
 * Returns the LaTeX label key under `pos` inside `\label{...}` or any `\ref`/`\eqref`/`\cref`/etc.
 * command, or `null` if the cursor is not on a label/reference key.
 */
export function findLabelKeyAt(doc: string, pos: number): string | null {
  for (const occ of scanLabelOccurrences(doc)) {
    if (occ.from <= pos && pos <= occ.to) {
      return occ.key;
    }
  }
  return null;
}

/**
 * Builds an atomic CodeMirror transaction renaming every occurrence of `oldKey` across
 * `\label`, `\ref`, `\eqref`, `\cref`, `\Cref`, `\autoref`, `\pageref`, `\nameref`, `\vref`
 * in `state`, skipping commented-out occurrences.
 */
export function renameLatexLabelInState(
  state: EditorState,
  oldKey: string,
  newKey: string,
): { spec: TransactionSpec; count: number } | null {
  if (state.readOnly) return null;
  const trimmed = newKey.trim();
  if (!trimmed || trimmed === oldKey || /[\s{},%]/.test(trimmed)) return null;

  const doc = state.doc.toString();
  const matches = scanLabelOccurrences(doc).filter((occ) => occ.key === oldKey);
  if (matches.length === 0) return null;

  return {
    spec: {
      changes: matches.map((occ) => ({ from: occ.from, to: occ.to, insert: trimmed })),
      userEvent: "input",
    },
    count: matches.length,
  };
}
