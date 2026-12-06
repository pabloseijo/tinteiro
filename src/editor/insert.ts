import { snippet } from "@codemirror/autocomplete";
import type { EditorView } from "@codemirror/view";

/** Common symbols as [command, glyph]; each needs math mode. */
export const symbols: [string, string][] = [
  ["\\alpha", "α"],
  ["\\beta", "β"],
  ["\\gamma", "γ"],
  ["\\delta", "δ"],
  ["\\epsilon", "ε"],
  ["\\lambda", "λ"],
  ["\\mu", "μ"],
  ["\\pi", "π"],
  ["\\sigma", "σ"],
  ["\\omega", "ω"],
  ["\\Delta", "Δ"],
  ["\\Omega", "Ω"],
  ["\\pm", "±"],
  ["\\times", "×"],
  ["\\leq", "≤"],
  ["\\geq", "≥"],
  ["\\neq", "≠"],
  ["\\approx", "≈"],
  ["\\infty", "∞"],
  ["\\rightarrow", "→"],
  ["\\sum", "∑"],
  ["\\int", "∫"],
];

// Snippet templates treat braces as field syntax, so literal text escapes them.
const literal = (text: string) => text.replace(/[{}]/g, "\\$&");

export function figureTemplate(path: string, caption: string): string {
  const name = path.replace(/^.*\//, "").replace(/\.[^.]*$/, "");
  return [
    "\\begin{figure}[htbp]",
    "  \\centering",
    `  \\includegraphics[width=\\linewidth]\\{${literal(path)}\\}`,
    `  \\caption{\${${literal(caption)}}}`,
    `  \\label{fig:\${${literal(name.replace(/[^\w-]/g, "-"))}}}`,
    "\\end{figure}",
  ].join("\n");
}

export function tableTemplate(caption: string): string {
  return [
    "\\begin{table}[htbp]",
    "  \\centering",
    "  \\begin{tabular}{ll}",
    "    \\hline",
    "    ${A} & ${B} \\\\",
    "    \\hline",
    "    ${} & ${} \\\\",
    "    \\hline",
    "  \\end{tabular}",
    `  \\caption{\${${literal(caption)}}}`,
    "  \\label{tab:${}}",
    "\\end{table}",
  ].join("\n");
}

export type TableAlign = "l" | "c" | "r";

const SUPPORTED_FIGURE_EXTS = new Set(["png", "jpg", "jpeg", "webp", "pdf"]);

/** Builds a safe relative path under `figures/` for a dropped or pasted image/PDF file. */
export function safeFigurePath(filename: string, mime: string, suffix: string): string | null {
  const extFromName = filename.match(/\.([a-z0-9]+)$/i)?.[1]?.toLowerCase() ?? "";
  let ext = SUPPORTED_FIGURE_EXTS.has(extFromName) ? extFromName : "";
  if (!ext) {
    if (mime === "image/png") ext = "png";
    else if (mime === "image/jpeg") ext = "jpg";
    else if (mime === "image/webp") ext = "webp";
    else if (mime === "application/pdf") ext = "pdf";
  }
  if (!ext) return null;
  if (ext === "jpeg") ext = "jpg";

  const stem = filename
    .replace(/\.[^.]+$/, "")
    .normalize("NFKD")
    .replace(/[\u0300-\u036f]/g, "")
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "")
    .slice(0, 48);
  const cleanStem = stem || "figure";
  return `figures/${cleanStem}-${suffix}.${ext}`;
}

export interface TableBuilderOptions {
  rows: string[][];
  alignments: TableAlign[];
  booktabs: boolean;
  headerRow: boolean;
  caption: string;
  label: string;
}

function escapeCell(text: string): string {
  return text.replace(/([%&_#])/g, "\\$1").trim();
}

/** Builds a clean LaTeX `table`/`tabular` environment from the visual table builder. */
export function buildLatexTable(opts: TableBuilderOptions): string {
  const cols = Math.max(1, opts.alignments.length);
  const spec = opts.alignments.slice(0, cols).join("");
  const top = opts.booktabs ? "    \\toprule" : "    \\hline";
  const mid = opts.booktabs ? "    \\midrule" : "    \\hline";
  const bottom = opts.booktabs ? "    \\bottomrule" : "    \\hline";

  const lines = ["\\begin{table}[htbp]", "  \\centering", `  \\begin{tabular}{${spec}}`, top];
  opts.rows.forEach((row, rIdx) => {
    const cells = Array.from({ length: cols }, (_, cIdx) => {
      const raw = escapeCell(row[cIdx] ?? "");
      return opts.headerRow && rIdx === 0 && raw ? `\\textbf{${raw}}` : raw;
    });
    lines.push(`    ${cells.join(" & ")} \\\\`);
    if (opts.headerRow && rIdx === 0 && opts.rows.length > 1) {
      lines.push(mid);
    }
  });
  lines.push(bottom, "  \\end{tabular}");
  if (opts.caption.trim()) {
    lines.push(`  \\caption{${escapeCell(opts.caption)}}`);
  }
  const cleanLabel = opts.label.trim().replace(/[^\w:-]/g, "-");
  if (cleanLabel) {
    lines.push(`  \\label{${cleanLabel.startsWith("tab:") ? cleanLabel : `tab:${cleanLabel}`}}`);
  }
  lines.push("\\end{table}");
  return lines.join("\n");
}

/** Whether `before` (text up to the cursor) leaves the cursor inside math. */
const withoutComments = (text: string) => text.replace(/(^|[^\\])%.*$/gm, "$1");

export function inMath(before: string): boolean {
  let math = false;
  const code = withoutComments(before);
  const token =
    /\\\\|\\\$|\$\$?|\\[()[\]]|\\(begin|end)\{(equation|align|gather|multline|displaymath|math|eqnarray)\*?\}/g;
  for (const [text, edge] of code.matchAll(token)) {
    if (text === "\\\\" || text === "\\$") continue;
    if (text.startsWith("$")) math = !math;
    else if (edge) math = edge === "begin";
    else math = text === "\\(" || text === "\\[";
  }
  return math;
}

/** Wraps a symbol in `$…$` unless the cursor is already in math. */
export function symbolText(command: string, before: string): string {
  return inMath(before) ? command : `$${command}$`;
}

/** Returns a `\usepackage` line to add before `\begin{document}`, if the preamble lacks it. */
export function missingPackage(doc: string, name: string): { at: number; text: string } | null {
  const begin = doc.indexOf("\\begin{document}");
  if (begin < 0) return null;
  const used = new RegExp(`\\\\usepackage(\\[[^\\]]*\\])?\\{[^}]*\\b${name}\\b`);
  return used.test(withoutComments(doc.slice(0, begin)))
    ? null
    : { at: begin, text: `\\usepackage{${name}}\n` };
}

/** Inserts a snippet over the selection, adding `package` to this file's preamble when needed. */
export function insertSnippet(view: EditorView, template: string, packageName?: string): void {
  const { from, to } = view.state.selection.main;
  if (template.startsWith("\\begin{")) {
    // Environments go on lines of their own.
    const { doc } = view.state;
    if (doc.sliceString(doc.lineAt(from).from, from).trim()) template = "\n" + template;
    if (doc.sliceString(to, doc.lineAt(to).to).trim()) template += "\n";
  }
  snippet(template)(view, null, from, to);
  const added = packageName && missingPackage(view.state.doc.toString(), packageName);
  if (added) view.dispatch({ changes: { from: added.at, insert: added.text } });
  view.focus();
}
