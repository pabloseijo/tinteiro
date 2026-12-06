import type { Completion, CompletionContext, CompletionSource } from "@codemirror/autocomplete";
import type { BibEntry } from "../ipc/bindings/BibEntry";
import type { IndexReference } from "../ipc/bindings/IndexReference";

type CompletionData = {
  labels: IndexReference[];
  bibliography: BibEntry[];
  tex: string[];
  graphics: string[];
};

const commands = [
  "addbibresource",
  "appendix",
  "author",
  "begin",
  "bibliography",
  "bibliographystyle",
  "caption",
  "chapter",
  "cite",
  "citep",
  "citet",
  "cref",
  "documentclass",
  "emph",
  "end",
  "eqref",
  "footnote",
  "frac",
  "hline",
  "href",
  "include",
  "includegraphics",
  "input",
  "item",
  "label",
  "maketitle",
  "multicolumn",
  "newcommand",
  "newenvironment",
  "newpage",
  "nocite",
  "pageref",
  "parencite",
  "part",
  "printbibliography",
  "ref",
  "renewcommand",
  "section",
  "subsection",
  "subsubsection",
  "tableofcontents",
  "textbf",
  "textcite",
  "textit",
  "texttt",
  "title",
  "url",
  "usepackage",
].map((name): Completion => ({ label: "\\" + name, type: "function" }));

const mathSymbols: Completion[] = (
  [
    ["alpha", "α"],
    ["beta", "β"],
    ["gamma", "γ"],
    ["delta", "δ"],
    ["epsilon", "ϵ"],
    ["varepsilon", "ε"],
    ["zeta", "ζ"],
    ["eta", "η"],
    ["theta", "θ"],
    ["iota", "ι"],
    ["kappa", "κ"],
    ["lambda", "λ"],
    ["mu", "μ"],
    ["nu", "ν"],
    ["xi", "ξ"],
    ["pi", "π"],
    ["rho", "ρ"],
    ["sigma", "σ"],
    ["tau", "τ"],
    ["phi", "ϕ"],
    ["varphi", "φ"],
    ["chi", "χ"],
    ["psi", "ψ"],
    ["omega", "ω"],
    ["Gamma", "Γ"],
    ["Delta", "Δ"],
    ["Theta", "Θ"],
    ["Lambda", "Λ"],
    ["Pi", "Π"],
    ["Sigma", "Σ"],
    ["Phi", "Φ"],
    ["Psi", "Ψ"],
    ["Omega", "Ω"],
    ["sum", "∑"],
    ["prod", "∏"],
    ["int", "∫"],
    ["iint", "∬"],
    ["oint", "∮"],
    ["lim", "lim"],
    ["infty", "∞"],
    ["partial", "∂"],
    ["nabla", "∇"],
    ["sqrt", "√"],
    ["approx", "≈"],
    ["neq", "≠"],
    ["equiv", "≡"],
    ["leq", "≤"],
    ["geq", "≥"],
    ["ll", "≪"],
    ["gg", "≫"],
    ["pm", "±"],
    ["mp", "∓"],
    ["times", "×"],
    ["cdot", "·"],
    ["div", "÷"],
    ["rightarrow", "→"],
    ["leftarrow", "←"],
    ["Rightarrow", "⇒"],
    ["Leftarrow", "⇐"],
    ["leftrightarrow", "↔"],
    ["Leftrightarrow", "⇔"],
    ["mapsto", "↦"],
    ["forall", "∀"],
    ["exists", "∃"],
    ["in", "∈"],
    ["notin", "∉"],
    ["subset", "⊂"],
    ["subseteq", "⊆"],
    ["cup", "∪"],
    ["cap", "∩"],
    ["emptyset", "∅"],
    ["mathbb", "ℝ"],
    ["mathcal", "𝒜"],
    ["mathbf", "𝐀"],
    ["mathrm", "A"],
    ["text", "abc"],
    ["left", "("],
    ["right", ")"],
    ["vec", "→"],
    ["hat", "^"],
    ["bar", "¯"],
    ["tilde", "~"],
    ["dots", "…"],
    ["cdots", "⋯"],
    ["ldots", "…"],
  ] as const
).map(([name, detail]): Completion => ({ label: "\\" + name, detail, type: "constant" }));

const allCommands: Completion[] = [...commands, ...mathSymbols];

const references = new Set(["ref", "cref", "Cref", "eqref", "pageref", "label"]);
const citations = new Set([
  "cite",
  "citep",
  "citet",
  "citealt",
  "citealp",
  "parencite",
  "textcite",
  "autocite",
  "footcite",
  "nocite",
]);
const paths = new Set(["input", "include", "includegraphics"]);
const envCommands = new Set(["begin", "end"]);
const packageCommands = new Set(["usepackage", "RequirePackage"]);

const environments: Completion[] = [
  "abstract",
  "algorithm",
  "algorithmic",
  "align",
  "align*",
  "block",
  "bmatrix",
  "cases",
  "center",
  "column",
  "columns",
  "corollary",
  "definition",
  "description",
  "document",
  "enumerate",
  "equation",
  "equation*",
  "example",
  "figure",
  "figure*",
  "frame",
  "gather",
  "gather*",
  "itemize",
  "lemma",
  "lstlisting",
  "minipage",
  "minted",
  "pmatrix",
  "proof",
  "quote",
  "subfigure",
  "table",
  "table*",
  "tabular",
  "thebibliography",
  "theorem",
  "tikzpicture",
  "verbatim",
  "vmatrix",
].map((label): Completion => ({ label, type: "class" }));

const packages: Completion[] = [
  "algorithm2e",
  "algpseudocode",
  "amsmath",
  "amssymb",
  "amsthm",
  "babel",
  "biblatex",
  "booktabs",
  "caption",
  "cleveref",
  "csquotes",
  "enumitem",
  "fancyhdr",
  "float",
  "fontspec",
  "geometry",
  "graphicx",
  "hyperref",
  "lipsum",
  "listings",
  "longtable",
  "mathtools",
  "microtype",
  "minted",
  "multirow",
  "natbib",
  "pgfplots",
  "setspace",
  "siunitx",
  "subcaption",
  "tabularx",
  "tikz",
  "todonotes",
  "url",
  "xcolor",
].map((label): Completion => ({ label, type: "namespace" }));

function isEscaped(text: string, at: number): boolean {
  let backslashes = 0;
  while (at > 0 && text[--at] === "\\") backslashes++;
  return backslashes % 2 !== 0;
}

function inLiteralText(prefix: string): boolean {
  for (let at = 0; at < prefix.length; at++) {
    if (prefix[at] === "%") return true;
    if (prefix[at] !== "\\") continue;
    const verb = /^\\verb\*?([^a-zA-Z\s])/.exec(prefix.slice(at));
    if (verb) {
      const end = prefix.indexOf(verb[1]!, at + verb[0].length);
      if (end < 0) return true;
      at = end;
    } else {
      at++;
    }
  }
  return false;
}

function unique(options: Completion[]): Completion[] {
  const seen = new Set<string>();
  return options.filter(({ label }) => {
    if (seen.has(label)) return false;
    seen.add(label);
    return true;
  });
}

export function latexCompletion(data: () => CompletionData): CompletionSource {
  return (context: CompletionContext) => {
    if (context.state.readOnly) return null;
    const line = context.state.doc.lineAt(context.pos);
    const before = line.text.slice(0, context.pos - line.from);
    const after = line.text.slice(context.pos - line.from);
    if (inLiteralText(before)) return null;
    // Include a few preceding lines for wrapped arguments without reading the whole buffer.
    const start = Math.max(0, context.pos - 4096);
    const nearby = context.state.sliceDoc(start, context.pos);
    const argument = /\\([a-zA-Z]+)\*?(?:\s*\[[^\]]*\]){0,2}\s*\{([^{}%]*)$/.exec(nearby);
    const commandStart = start + (argument?.index ?? 0);
    if (
      argument &&
      !isEscaped(nearby, argument.index) &&
      !inLiteralText(
        context.state.sliceDoc(context.state.doc.lineAt(commandStart).from, commandStart),
      )
    ) {
      const name = argument[1]!;
      const isReference = references.has(name);
      const isCitation = citations.has(name);
      const isPath = paths.has(name);
      const isEnv = envCommands.has(name);
      const isPackage = packageCommands.has(name);
      if (isReference || isCitation || isPath || isEnv || isPackage) {
        const values = data();
        const raw = argument[2]!;
        const segment = isPath || isEnv ? raw : raw.slice(raw.lastIndexOf(",") + 1);
        const suffix = isPath || isEnv ? /^[^{}%]*/ : /^[^,{}%\s]*/;
        const right = (suffix.exec(after)?.[0] ?? "").trimEnd();
        let options: Completion[];
        if (isReference) {
          options = values.labels.map(({ value, file, line }) => ({
            label: value,
            detail: `${file}:${line}`,
            type: "reference",
          }));
        } else if (isCitation) {
          options = values.bibliography.map(({ key, author, year, title }) => ({
            label: key,
            detail: [author, year].filter(Boolean).join(" · "),
            info: title || undefined,
            type: "reference",
          }));
        } else if (isEnv) {
          options = environments;
        } else if (isPackage) {
          options = packages;
        } else {
          options = (name === "includegraphics" ? values.graphics : values.tex).map((label) => ({
            label,
            type: "file",
          }));
        }
        return {
          from: context.pos - segment.trimStart().length,
          to: context.pos + right.length,
          options: unique(options),
        };
      }
    }
    const command = /\\[a-zA-Z]*$/.exec(before);
    if (!command || isEscaped(before, command.index)) return null;
    const right = /^[a-zA-Z]*/.exec(after)?.[0].length ?? 0;
    return { from: line.from + command.index, to: context.pos + right, options: allCommands };
  };
}
