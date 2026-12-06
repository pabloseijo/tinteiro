import type { Extension } from "@codemirror/state";
import { EditorView, hoverTooltip } from "@codemirror/view";
import type { IndexReference } from "../ipc/bindings/IndexReference";
import type { RelPath } from "../ipc/bindings/RelPath";

export interface RefTargetHit {
  kind: "ref" | "include";
  key: string;
  from: number;
  to: number;
}

const REF_RE =
  /\\(?:ref|eqref|pageref|autoref|nameref|cref|Cref|vref|Vref|subref)\*?\s*\{([^{}%]+)\}/g;
const INCLUDE_RE = /\\(?:input|include|subfile)\s*\{([^{}%]+)\}/g;

function stripComment(lineText: string): string {
  const commentMatch = /(^|[^\\])%/.exec(lineText);
  const codeEnd = commentMatch ? commentMatch.index + commentMatch[1]!.length : lineText.length;
  return lineText.slice(0, codeEnd);
}

/** Finds a `\ref{...}` label key or `\input{...}` / `\include{...}` path under `offset`. */
export function findRefTargetAt(lineText: string, offset: number): RefTargetHit | null {
  if (offset < 0 || offset > lineText.length) return null;
  const code = stripComment(lineText);
  if (offset >= code.length) return null;

  REF_RE.lastIndex = 0;
  let match: RegExpExecArray | null;
  while ((match = REF_RE.exec(code)) !== null) {
    const braceStart = code.indexOf("{", match.index);
    const contentStart = braceStart + 1;
    const content = match[1]!;
    const contentEnd = contentStart + content.length;
    if (offset < contentStart || offset > contentEnd) continue;

    let cursor = contentStart;
    for (const part of content.split(",")) {
      const leading = part.length - part.trimStart().length;
      const trimmed = part.trim();
      const keyFrom = cursor + leading;
      const keyTo = keyFrom + trimmed.length;
      if (trimmed && offset >= keyFrom && offset <= keyTo) {
        return { kind: "ref", key: trimmed, from: keyFrom, to: keyTo };
      }
      cursor += part.length + 1;
    }
  }

  INCLUDE_RE.lastIndex = 0;
  while ((match = INCLUDE_RE.exec(code)) !== null) {
    const braceStart = code.indexOf("{", match.index);
    const contentStart = braceStart + 1;
    const raw = match[1]!;
    const leading = raw.length - raw.trimStart().length;
    const trimmed = raw.trim();
    const keyFrom = contentStart + leading;
    const keyTo = keyFrom + trimmed.length;
    if (trimmed && offset >= keyFrom && offset <= keyTo) {
      return { kind: "include", key: trimmed, from: keyFrom, to: keyTo };
    }
  }

  return null;
}

/** Resolves a LaTeX `\input` / `\include` target against the project's `.tex` files. */
export function resolveIncludePath(target: string, texFiles: string[]): RelPath | null {
  const normalized = target.replace(/\\/g, "/").replace(/^\.\//, "");
  const candidates = normalized.endsWith(".tex") ? [normalized] : [normalized, `${normalized}.tex`];
  for (const candidate of candidates) {
    const found = texFiles.find((file) => file === candidate);
    if (found) return found;
  }
  return null;
}

export interface RefNavigationOptions {
  getLabels: () => IndexReference[];
  getTexFiles: () => string[];
  onNavigate: (file: RelPath, line: number) => void;
}

function resolveHit(
  hit: RefTargetHit,
  options: RefNavigationOptions,
): { file: RelPath; line: number; label: string } | null {
  if (hit.kind === "ref") {
    const match = options.getLabels().find((item) => item.value === hit.key);
    if (!match) return null;
    return { file: match.file, line: match.line, label: `\\label{${match.value}}` };
  }
  const file = resolveIncludePath(hit.key, options.getTexFiles());
  if (!file) return null;
  return { file, line: 1, label: file };
}

/**
 * CodeMirror extension providing hover previews and Ctrl/Cmd+Click go-to-definition
 * for LaTeX `\ref{...}` labels and `\input{...}` / `\include{...}` files.
 */
export function refNavigationExtension(options: RefNavigationOptions): Extension {
  const hover = hoverTooltip(
    (view, pos) => {
      const line = view.state.doc.lineAt(pos);
      const hit = findRefTargetAt(line.text, pos - line.from);
      if (!hit) return null;
      const target = resolveHit(hit, options);
      if (!target) return null;

      return {
        pos: line.from + hit.from,
        end: line.from + hit.to,
        above: true,
        create() {
          const dom = document.createElement("div");
          dom.className = "cm-ref-hover";

          const keyEl = document.createElement("code");
          keyEl.className = "cm-ref-hover-key";
          keyEl.textContent = target.label;
          dom.appendChild(keyEl);

          const jump = document.createElement("button");
          jump.type = "button";
          jump.className = "cm-ref-hover-link";
          jump.textContent =
            hit.kind === "ref" ? `${target.file}:${target.line}` : `${target.file}`;
          jump.addEventListener("mousedown", (event) => {
            event.preventDefault();
            options.onNavigate(target.file, target.line);
          });
          dom.appendChild(jump);

          return { dom };
        },
      };
    },
    { hoverTime: 260 },
  );

  const click = EditorView.domEventHandlers({
    mousedown(event, view) {
      if (!(event.ctrlKey || event.metaKey) || event.button !== 0) return false;
      const pos = view.posAtCoords({ x: event.clientX, y: event.clientY });
      if (pos === null) return false;
      const line = view.state.doc.lineAt(pos);
      const hit = findRefTargetAt(line.text, pos - line.from);
      if (!hit) return false;
      const target = resolveHit(hit, options);
      if (!target) return false;
      event.preventDefault();
      options.onNavigate(target.file, target.line);
      return true;
    },
  });

  return [hover, click];
}
