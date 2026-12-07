import type { EditorState, TransactionSpec } from "@codemirror/state";

const HEADING_COMMANDS = ["section", "subsection", "subsubsection", "paragraph"] as const;

function convertInlineMarkdown(text: string): string {
  // Split around inline math ($...$ or $$...$$) so math expressions stay untouched.
  const parts = text.split(/(\$\$[^$]*\$\$|(?<!\\)\$[^$\n]+\$)/g);
  return parts
    .map((part, idx) => {
      if (idx % 2 === 1) return part;

      // Protect inline code spans first so ** or * inside code is not transformed.
      const codeSpans: string[] = [];
      let out = part.replace(/`([^`\n]+)`/g, (_m, code: string) => {
        const escaped = code.replace(/(?<!\\)([_%#&])/g, "\\$1");
        const token = `@@TINTEIRO_CODE_${codeSpans.length}@@`;
        codeSpans.push(`\\texttt{${escaped}}`);
        return token;
      });

      // Markdown links: [label](url) -> \href{url}{label}
      out = out.replace(
        /(?<!!)\[([^\]\n]+)\]\(([^)\s]+)\)/g,
        (_m, label: string, url: string) => `\\href{${url}}{${label}}`,
      );

      // Bold: **text** or __text__
      out = out.replace(/\*\*([^*\n]+)\*\*/g, "\\textbf{$1}");
      out = out.replace(/(^|[\s([{"'])__([^_\n]+)__(?=$|[\s)\]}"'.,;:!?])/g, "$1\\textbf{$2}");

      // Italic: *text* (avoiding LaTeX starred commands like \section* or escaped \*)
      out = out.replace(/(?<!\\|\w)\*([^*\n]+)\*(?!\*)/g, "\\emph{$1}");

      // Restore protected inline code spans.
      return out.replace(/@@TINTEIRO_CODE_(\d+)@@/g, (_m, i: string) => codeSpans[Number(i)] ?? "");
    })
    .join("");
}

/**
 * Converts Markdown syntax (headings, fenced code blocks, unordered/ordered lists,
 * bold, italic, inline code, and links) into LaTeX while preserving math spans.
 */
export function markdownToLatexText(input: string): string {
  const lines = input.split("\n");
  const out: string[] = [];
  let inCodeFence = false;
  let listMode: "itemize" | "enumerate" | null = null;
  let listIndent = "";

  const closeList = () => {
    if (listMode) {
      out.push(`${listIndent}\\end{${listMode}}`);
      listMode = null;
      listIndent = "";
    }
  };

  for (const rawLine of lines) {
    if (/^\s*```/.test(rawLine)) {
      closeList();
      const indent = /^(\s*)/.exec(rawLine)?.[1] ?? "";
      if (!inCodeFence) {
        inCodeFence = true;
        out.push(`${indent}\\begin{verbatim}`);
      } else {
        inCodeFence = false;
        out.push(`${indent}\\end{verbatim}`);
      }
      continue;
    }

    if (inCodeFence) {
      out.push(rawLine);
      continue;
    }

    const headingMatch = /^(\s*)(#{1,4})\s+(.+?)\s*#*$/.exec(rawLine);
    if (headingMatch) {
      closeList();
      const indent = headingMatch[1] ?? "";
      const level = Math.min(headingMatch[2]!.length, HEADING_COMMANDS.length) - 1;
      const cmd = HEADING_COMMANDS[level] ?? "paragraph";
      out.push(`${indent}\\${cmd}{${convertInlineMarkdown(headingMatch[3]!.trim())}}`);
      continue;
    }

    const ulMatch = /^(\s*)[-*+]\s+(.+)$/.exec(rawLine);
    if (ulMatch) {
      const indent = ulMatch[1] ?? "";
      if (listMode !== "itemize") {
        closeList();
        listMode = "itemize";
        listIndent = indent;
        out.push(`${indent}\\begin{itemize}`);
      }
      out.push(`${listIndent}  \\item ${convertInlineMarkdown(ulMatch[2]!.trim())}`);
      continue;
    }

    const olMatch = /^(\s*)\d+[.)]\s+(.+)$/.exec(rawLine);
    if (olMatch) {
      const indent = olMatch[1] ?? "";
      if (listMode !== "enumerate") {
        closeList();
        listMode = "enumerate";
        listIndent = indent;
        out.push(`${indent}\\begin{enumerate}`);
      }
      out.push(`${listIndent}  \\item ${convertInlineMarkdown(olMatch[2]!.trim())}`);
      continue;
    }

    closeList();
    out.push(convertInlineMarkdown(rawLine));
  }

  closeList();
  if (inCodeFence) {
    out.push("\\end{verbatim}");
  }

  return out.join("\n");
}

/**
 * Converts Markdown in the active selection (or current line if no selection is active)
 * into LaTeX markup.
 */
export function convertMarkdownToLatex(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const sel = state.selection.main;
  const from = sel.empty ? state.doc.lineAt(sel.head).from : sel.from;
  const to = sel.empty ? state.doc.lineAt(sel.head).to : sel.to;
  const original = state.doc.sliceString(from, to);
  const converted = markdownToLatexText(original);
  if (converted === original) return null;
  return {
    changes: { from, to, insert: converted },
    selection: { anchor: from, head: from + converted.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}
