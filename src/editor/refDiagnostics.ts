import { StateEffect, StateField, type Extension } from "@codemirror/state";
import { Decoration, EditorView } from "@codemirror/view";
import { t } from "../i18n/index.svelte";

export interface UnresolvedRef {
  from: number;
  to: number;
  kind: "ref" | "cite" | "duplicateLabel";
  key: string;
}

const REF_RE =
  /\\(?:ref|eqref|pageref|autoref|nameref|cref|Cref|vref|Vref|subref)\*?\s*\{([^{}%]+)\}/g;
const CITE_RE =
  /\\(?:cite|citep|citet|citealt|citealp|parencite|textcite|autocite|footcite|nocite)\*?(?:\s*\[[^\]]*\]){0,2}\s*\{([^{}%]+)\}/g;
const LABEL_RE = /\\label\s*\{([^{}%]+)\}/g;

/** Returns the set of label names that are defined more than once across the project. */
export function findDuplicateLabels(labels: Iterable<{ value: string }>): Set<string> {
  const seen = new Set<string>();
  const duplicates = new Set<string>();
  for (const { value } of labels) {
    if (seen.has(value)) duplicates.add(value);
    else seen.add(value);
  }
  return duplicates;
}

function stripComment(lineText: string): string {
  const commentMatch = /(^|[^\\])%/.exec(lineText);
  const codeEnd = commentMatch ? commentMatch.index + commentMatch[1]!.length : lineText.length;
  return lineText.slice(0, codeEnd);
}

function collectMissing(
  code: string,
  lineOffset: number,
  regex: RegExp,
  kind: "ref" | "cite",
  known: ReadonlySet<string>,
  out: UnresolvedRef[],
): void {
  regex.lastIndex = 0;
  let match: RegExpExecArray | null;
  while ((match = regex.exec(code)) !== null) {
    const braceStart = code.indexOf("{", match.index);
    const contentStart = braceStart + 1;
    const content = match[1]!;
    let cursor = contentStart;
    for (const part of content.split(",")) {
      const leading = part.length - part.trimStart().length;
      const trimmed = part.trim();
      const from = lineOffset + cursor + leading;
      const to = from + trimmed.length;
      if (trimmed && !known.has(trimmed)) {
        out.push({ from, to, kind, key: trimmed });
      }
      cursor += part.length + 1;
    }
  }
}

/**
 * Finds `\ref{...}` and `\cite{...}` keys in `text` that are missing from the project index.
 * Citations are only checked when the project has at least one indexed BibTeX entry.
 */
export function findUnresolvedRefs(
  text: string,
  knownLabels: ReadonlySet<string>,
  knownCitations: ReadonlySet<string>,
  duplicateLabels?: ReadonlySet<string>,
): UnresolvedRef[] {
  const results: UnresolvedRef[] = [];
  const checkCitations = knownCitations.size > 0;
  const checkDuplicates = (duplicateLabels?.size ?? 0) > 0;
  let lineOffset = 0;
  const lines = text.split("\n");

  for (const rawLine of lines) {
    const code = stripComment(rawLine);
    collectMissing(code, lineOffset, REF_RE, "ref", knownLabels, results);
    if (checkCitations) {
      collectMissing(code, lineOffset, CITE_RE, "cite", knownCitations, results);
    }
    if (checkDuplicates && duplicateLabels) {
      LABEL_RE.lastIndex = 0;
      let match: RegExpExecArray | null;
      while ((match = LABEL_RE.exec(code)) !== null) {
        const braceStart = code.indexOf("{", match.index);
        const raw = match[1]!;
        const leading = raw.length - raw.trimStart().length;
        const trimmed = raw.trim();
        if (trimmed && duplicateLabels.has(trimmed)) {
          const from = lineOffset + braceStart + 1 + leading;
          results.push({ from, to: from + trimmed.length, kind: "duplicateLabel", key: trimmed });
        }
      }
    }
    lineOffset += rawLine.length + 1;
  }

  results.sort((a, b) => a.from - b.from || a.to - b.to);
  return results;
}

export const setUnresolvedRefs = StateEffect.define<UnresolvedRef[]>();

const unresolvedField = StateField.define<UnresolvedRef[]>({
  create: () => [],
  update(previous, tr) {
    for (const effect of tr.effects) {
      if (effect.is(setUnresolvedRefs)) return effect.value;
    }
    return tr.docChanged ? [] : previous;
  },
  provide: (field) =>
    EditorView.decorations.from(field, (items) =>
      Decoration.set(
        items.map(({ from, to, kind, key }) =>
          Decoration.mark({
            class: "cm-unresolved-ref",
            attributes: {
              title:
                kind === "ref"
                  ? t("editor.unresolvedLabel", { key })
                  : kind === "cite"
                    ? t("editor.unresolvedCite", { key })
                    : t("editor.duplicateLabel", { key }),
            },
          }).range(from, to),
        ),
        true,
      ),
    ),
});

export function refDiagnosticsExtension(): Extension {
  return unresolvedField;
}
