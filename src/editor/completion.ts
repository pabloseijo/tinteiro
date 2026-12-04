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
      if (isReference || isCitation || isPath) {
        const values = data();
        const raw = argument[2]!;
        const segment = isPath ? raw : raw.slice(raw.lastIndexOf(",") + 1);
        const suffix = isPath ? /^[^{}%]*/ : /^[^,{}%\s]*/;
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
    return { from: line.from + command.index, to: context.pos + right, options: commands };
  };
}
