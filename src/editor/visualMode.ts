import { RangeSetBuilder, StateField, type EditorState, type Extension } from "@codemirror/state";
import { Decoration, type DecorationSet, EditorView, WidgetType } from "@codemirror/view";
import katex from "katex";

export type VisualSpanKind =
  "heading" | "bold" | "italic" | "code" | "inline-math" | "display-math" | "figure" | "list-item";

export interface VisualSpanItem {
  kind: VisualSpanKind;
  from: number;
  to: number;
  innerFrom: number;
  innerTo: number;
  level?: number;
  meta?: string;
}

class MathWidget extends WidgetType {
  constructor(
    readonly tex: string,
    readonly displayMode: boolean,
  ) {
    super();
  }

  eq(other: MathWidget): boolean {
    return this.tex === other.tex && this.displayMode === other.displayMode;
  }

  toDOM(): HTMLElement {
    const el = document.createElement(this.displayMode ? "div" : "span");
    el.className = this.displayMode ? "cm-visual-math-block" : "cm-visual-math-inline";
    try {
      katex.render(this.tex, el, {
        displayMode: this.displayMode,
        throwOnError: false,
        trust: false,
        maxExpand: 500,
      });
    } catch {
      el.textContent = this.tex;
    }
    return el;
  }
}

class FigureWidget extends WidgetType {
  constructor(readonly path: string) {
    super();
  }

  eq(other: FigureWidget): boolean {
    return this.path === other.path;
  }

  toDOM(): HTMLElement {
    const el = document.createElement("span");
    el.className = "cm-visual-figure";
    el.textContent = `Figure: ${this.path}`;
    return el;
  }
}

class BulletWidget extends WidgetType {
  eq(): boolean {
    return true;
  }

  toDOM(): HTMLElement {
    const el = document.createElement("span");
    el.className = "cm-visual-bullet";
    el.textContent = "•";
    return el;
  }
}

const HEADING_LEVELS: Record<string, number> = {
  part: 1,
  chapter: 1,
  section: 2,
  subsection: 3,
  subsubsection: 4,
};

const INLINE_FORMATS: Record<string, VisualSpanKind> = {
  textbf: "bold",
  emph: "italic",
  textit: "italic",
  texttt: "code",
};

const VERBATIM_ENVS = new Set(["verbatim", "verbatim*", "Verbatim", "lstlisting", "minted"]);

function findBracedArg(text: string, from: number, limit: number): [number, number, number] | null {
  let i = from;
  while (i < limit && (text[i] === " " || text[i] === "\t")) i++;
  if (i >= limit || text[i] !== "{") return null;
  const innerFrom = i + 1;
  let depth = 1;
  i++;
  while (i < limit) {
    if (text[i] === "\\" && i + 1 < limit) {
      i += 2;
      continue;
    }
    if (text[i] === "{") depth++;
    else if (text[i] === "}") {
      depth--;
      if (depth === 0) return [innerFrom, i, i + 1];
    }
    i++;
  }
  return null;
}

function skipOptionalStarAndBracket(text: string, from: number, limit: number): number {
  let i = from;
  if (i < limit && text[i] === "*") i++;
  while (i < limit && (text[i] === " " || text[i] === "\t")) i++;
  if (i < limit && text[i] === "[") {
    let depth = 1;
    i++;
    while (i < limit && depth > 0) {
      if (text[i] === "[") depth++;
      else if (text[i] === "]") depth--;
      i++;
    }
  }
  return i;
}

/** Projects a LaTeX source string into non-overlapping, in-bounds visual spans. */
export function findVisualSpans(text: string): VisualSpanItem[] {
  const beginDoc = text.indexOf("\\begin{document}");
  const startOffset = beginDoc >= 0 ? beginDoc + "\\begin{document}".length : 0;
  const endDoc = text.lastIndexOf("\\end{document}");
  const limit = endDoc >= startOffset ? endDoc : text.length;

  const spans: VisualSpanItem[] = [];
  let i = startOffset;

  while (i < limit) {
    const ch = text[i];

    // Skip % comments to end of line.
    if (ch === "%") {
      const nl = text.indexOf("\n", i);
      i = nl >= 0 && nl < limit ? nl + 1 : limit;
      continue;
    }

    // Inline or display $ math.
    if (ch === "$") {
      const isDisplay = text[i + 1] === "$";
      const delim = isDisplay ? "$$" : "$";
      const close = text.indexOf(delim, i + delim.length);
      if (close > i + delim.length && close < limit) {
        const inner = text.slice(i + delim.length, close);
        if (isDisplay || !inner.includes("\n\n")) {
          spans.push({
            kind: isDisplay ? "display-math" : "inline-math",
            from: i,
            to: close + delim.length,
            innerFrom: i + delim.length,
            innerTo: close,
          });
          i = close + delim.length;
          continue;
        }
      }
      i += delim.length;
      continue;
    }

    if (ch === "\\") {
      // Display math \[ ... \]
      if (text[i + 1] === "[") {
        const close = text.indexOf("\\]", i + 2);
        if (close > i + 2 && close < limit) {
          spans.push({
            kind: "display-math",
            from: i,
            to: close + 2,
            innerFrom: i + 2,
            innerTo: close,
          });
          i = close + 2;
          continue;
        }
        i += 2;
        continue;
      }

      // Read command name.
      let nameEnd = i + 1;
      while (nameEnd < limit && /[A-Za-z@]/.test(text[nameEnd] ?? "")) nameEnd++;
      if (nameEnd === i + 1) {
        i += 2; // Escaped symbol like \% or \\
        continue;
      }
      const cmd = text.slice(i + 1, nameEnd);

      // Skip verbatim environments entirely.
      if (cmd === "begin") {
        const arg = findBracedArg(text, nameEnd, limit);
        if (arg) {
          const env = text.slice(arg[0], arg[1]).trim();
          if (VERBATIM_ENVS.has(env)) {
            const endMarker = `\\end{${env}}`;
            const close = text.indexOf(endMarker, arg[2]);
            i = close >= 0 && close < limit ? close + endMarker.length : limit;
            continue;
          }
        }
      }

      const headingLevel = HEADING_LEVELS[cmd];
      if (headingLevel !== undefined) {
        const afterOpt = skipOptionalStarAndBracket(text, nameEnd, limit);
        const arg = findBracedArg(text, afterOpt, limit);
        if (arg) {
          spans.push({
            kind: "heading",
            from: i,
            to: arg[2],
            innerFrom: arg[0],
            innerTo: arg[1],
            level: headingLevel,
          });
          i = arg[2];
          continue;
        }
      }

      const fmt = INLINE_FORMATS[cmd];
      if (fmt !== undefined) {
        const arg = findBracedArg(text, nameEnd, limit);
        if (arg) {
          spans.push({
            kind: fmt,
            from: i,
            to: arg[2],
            innerFrom: arg[0],
            innerTo: arg[1],
          });
          i = arg[2];
          continue;
        }
      }

      if (cmd === "includegraphics") {
        const afterOpt = skipOptionalStarAndBracket(text, nameEnd, limit);
        const arg = findBracedArg(text, afterOpt, limit);
        if (arg) {
          spans.push({
            kind: "figure",
            from: i,
            to: arg[2],
            innerFrom: arg[0],
            innerTo: arg[1],
            meta: text.slice(arg[0], arg[1]).trim(),
          });
          i = arg[2];
          continue;
        }
      }

      if (cmd === "item") {
        spans.push({
          kind: "list-item",
          from: i,
          to: nameEnd,
          innerFrom: i,
          innerTo: nameEnd,
        });
        i = nameEnd;
        continue;
      }

      i = nameEnd;
      continue;
    }

    i++;
  }

  return spans;
}

function selectionTouches(state: EditorState, from: number, to: number): boolean {
  for (const range of state.selection.ranges) {
    if (range.from <= to && range.to >= from) return true;
  }
  return false;
}

export function buildVisualDecorations(
  state: EditorState,
  cachedSpans?: VisualSpanItem[],
): DecorationSet {
  const spans = cachedSpans ?? findVisualSpans(state.doc.toString());
  const builder = new RangeSetBuilder<Decoration>();

  for (const span of spans) {
    if (selectionTouches(state, span.from, span.to)) continue;

    if (span.kind === "inline-math" || span.kind === "display-math") {
      const tex = state.sliceDoc(span.innerFrom, span.innerTo);
      const isDisplay = span.kind === "display-math";
      builder.add(
        span.from,
        span.to,
        Decoration.replace({ widget: new MathWidget(tex, isDisplay) }),
      );
      continue;
    }

    if (span.kind === "figure") {
      builder.add(
        span.from,
        span.to,
        Decoration.replace({ widget: new FigureWidget(span.meta ?? "") }),
      );
      continue;
    }

    if (span.kind === "list-item") {
      builder.add(span.from, span.to, Decoration.replace({ widget: new BulletWidget() }));
      continue;
    }

    // Heading or inline formatting: hide opening command, style inner text, hide closing `}`.
    if (span.from < span.innerFrom) {
      builder.add(span.from, span.innerFrom, Decoration.replace({}));
    }
    if (span.innerFrom < span.innerTo) {
      const cls =
        span.kind === "heading"
          ? `cm-visual-heading cm-visual-h${span.level ?? 2}`
          : `cm-visual-${span.kind}`;
      builder.add(span.innerFrom, span.innerTo, Decoration.mark({ class: cls }));
    }
    if (span.innerTo < span.to) {
      builder.add(span.innerTo, span.to, Decoration.replace({}));
    }
  }

  return builder.finish();
}

const visualSpansField = StateField.define<VisualSpanItem[]>({
  create: (state) => findVisualSpans(state.doc.toString()),
  update: (spans, tr) => (tr.docChanged ? findVisualSpans(tr.state.doc.toString()) : spans),
});

export const visualDecorationsField = StateField.define<DecorationSet>({
  create: (state) => buildVisualDecorations(state, state.field(visualSpansField, false)),
  update: (value, tr) => {
    if (tr.docChanged || tr.selection) {
      return buildVisualDecorations(tr.state, tr.state.field(visualSpansField, false));
    }
    return value;
  },
  provide: (field) => EditorView.decorations.from(field),
});

const visualTheme = EditorView.baseTheme({
  ".cm-visual-heading": {
    fontFamily: "var(--font-ui, system-ui, sans-serif)",
    fontWeight: "700",
    color: "var(--text)",
  },
  ".cm-visual-h1": { fontSize: "1.45em" },
  ".cm-visual-h2": { fontSize: "1.25em" },
  ".cm-visual-h3": { fontSize: "1.12em" },
  ".cm-visual-h4": { fontSize: "1.04em" },
  ".cm-visual-bold": { fontWeight: "700" },
  ".cm-visual-italic": { fontStyle: "italic" },
  ".cm-visual-code": {
    fontFamily: '"JetBrains Mono", Consolas, monospace',
    backgroundColor: "var(--panel)",
    padding: "0 3px",
    borderRadius: "3px",
  },
  ".cm-visual-math-inline": {
    display: "inline-block",
    padding: "0 2px",
  },
  ".cm-visual-math-block": {
    display: "inline-block",
    padding: "4px 8px",
    borderRadius: "4px",
    backgroundColor: "var(--panel)",
  },
  ".cm-visual-figure": {
    display: "inline-block",
    padding: "1px 8px",
    borderRadius: "4px",
    border: "1px solid var(--border-strong)",
    backgroundColor: "var(--panel)",
    color: "var(--text-muted)",
    fontSize: "12px",
  },
  ".cm-visual-bullet": {
    color: "var(--accent)",
    fontWeight: "700",
    paddingRight: "4px",
  },
});

export function visualModeExtension(): Extension {
  return [visualSpansField, visualDecorationsField, visualTheme];
}
