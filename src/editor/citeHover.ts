import type { Extension } from "@codemirror/state";
import { hoverTooltip } from "@codemirror/view";
import type { BibEntry } from "../ipc/bindings/BibEntry";

export interface CiteKeyHit {
  key: string;
  from: number;
  to: number;
}

const CITE_RE =
  /\\(?:cite|citep|citet|citealt|citealp|parencite|textcite|autocite|footcite|nocite)\*?(?:\s*\[[^\]]*\]){0,2}\s*\{([^{}%]+)\}/g;

/** Finds the specific citation key under `offset` within a single line of LaTeX. */
export function findCiteKeyAt(lineText: string, offset: number): CiteKeyHit | null {
  if (offset < 0 || offset > lineText.length) return null;
  const commentMatch = /(^|[^\\])%/.exec(lineText);
  const codeEnd = commentMatch ? commentMatch.index + commentMatch[1]!.length : lineText.length;
  if (offset >= codeEnd) return null;

  const code = lineText.slice(0, codeEnd);
  CITE_RE.lastIndex = 0;
  let match: RegExpExecArray | null;
  while ((match = CITE_RE.exec(code)) !== null) {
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
        return { key: trimmed, from: keyFrom, to: keyTo };
      }
      cursor += part.length + 1;
    }
  }
  return null;
}

/** CodeMirror hover tooltip showing BibTeX metadata when hovering over a citation key. */
export function citeHoverExtension(getEntries: () => BibEntry[]): Extension {
  return hoverTooltip(
    (view, pos) => {
      const line = view.state.doc.lineAt(pos);
      const hit = findCiteKeyAt(line.text, pos - line.from);
      if (!hit) return null;
      const entry = getEntries().find((item) => item.key === hit.key);
      if (!entry) return null;
      return {
        pos: line.from + hit.from,
        end: line.from + hit.to,
        above: true,
        create() {
          const dom = document.createElement("div");
          dom.className = "cm-cite-hover";

          if (entry.title) {
            const title = document.createElement("div");
            title.className = "cm-cite-hover-title";
            title.textContent = entry.title;
            dom.appendChild(title);
          }

          const metaParts = [entry.author, entry.year].filter(Boolean);
          if (metaParts.length) {
            const meta = document.createElement("div");
            meta.className = "cm-cite-hover-meta";
            meta.textContent = metaParts.join(" · ");
            dom.appendChild(meta);
          }

          const keyEl = document.createElement("code");
          keyEl.className = "cm-cite-hover-key";
          keyEl.textContent = entry.key;
          dom.appendChild(keyEl);

          return { dom };
        },
      };
    },
    { hoverTime: 260 },
  );
}
