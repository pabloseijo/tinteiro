import type { Extension } from "@codemirror/state";
import { hoverTooltip } from "@codemirror/view";
import katex from "katex";

export interface MathRange {
  from: number;
  to: number;
  tex: string;
  displayMode: boolean;
}

const MATH_TOKEN =
  /\$\$([\s\S]+?)\$\$|\\\[([\s\S]+?)\\\]|\\begin\{(equation|align|gather|multline|flalign|eqnarray)\*?\}([\s\S]+?)\\end\{\3\*?\}|(?<!\\)\$([^$\n]+?)(?<!\\)\$|\\\(([\s\S]+?)\\\)/g;

function inLineComment(text: string, index: number): boolean {
  const lineStart = text.lastIndexOf("\n", index - 1) + 1;
  const before = text.slice(lineStart, index);
  return /(^|[^\\])%/.test(before);
}

/** Finds the LaTeX math expression surrounding `pos`, if any. */
export function findMathAt(doc: string, pos: number): MathRange | null {
  if (pos < 0 || pos > doc.length) return null;
  const windowStart = Math.max(0, pos - 1500);
  const windowEnd = Math.min(doc.length, pos + 1500);
  const slice = doc.slice(windowStart, windowEnd);
  const relPos = pos - windowStart;

  MATH_TOKEN.lastIndex = 0;
  let match: RegExpExecArray | null;
  while ((match = MATH_TOKEN.exec(slice)) !== null) {
    const start = match.index;
    const end = start + match[0].length;
    if (relPos < start) break;
    if (relPos > end) continue;
    if (inLineComment(slice, start)) continue;

    const displayTex = match[1] ?? match[2] ?? match[4];
    const inlineTex = match[5] ?? match[6];
    const tex = (displayTex ?? inlineTex ?? "").trim();
    if (!tex) return null;

    return {
      from: windowStart + start,
      to: windowStart + end,
      tex,
      displayMode: displayTex !== undefined,
    };
  }
  return null;
}

/** CodeMirror hover tooltip that renders a live KaTeX preview over LaTeX math expressions. */
export function mathHoverExtension(): Extension {
  return hoverTooltip(
    (view, pos) => {
      const hit = findMathAt(view.state.doc.toString(), pos);
      if (!hit) return null;
      return {
        pos: hit.from,
        end: hit.to,
        above: true,
        create() {
          const dom = document.createElement("div");
          dom.className = "cm-math-hover";
          try {
            katex.render(hit.tex, dom, {
              displayMode: hit.displayMode,
              throwOnError: false,
              trust: false,
              maxExpand: 200,
            });
          } catch {
            dom.textContent = hit.tex;
          }
          return { dom };
        },
      };
    },
    { hoverTime: 260 },
  );
}
