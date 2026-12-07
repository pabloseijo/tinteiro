export interface LatexStats {
  words: number;
  chars: number;
  lines: number;
  mathBlocks: number;
}

const SKIP_ARG_COMMANDS =
  /\\(?:cite[a-z*]*|ref|eqref|pageref|autoref|cref|Cref|label|includegraphics|input|include|bibliography|bibliographystyle|begin|end|usepackage|documentclass|url|pagestyle|thispagestyle|vspace|hspace|setlength|addtolength)\*?(?:\[[^\]]*\])?(?:\{[^{}]*\})*/g;

const DISPLAY_MATH =
  /\$\$[\s\S]*?\$\$|\\\[[\s\S]*?\\\]|\\begin\{(equation|align|gather|multline|flalign|eqnarray)\*?\}[\s\S]*?\\end\{\1\*?\}/g;

const INLINE_MATH = /(?<!\\)\$[^$\n]+\$|\\\([\s\S]*?\\\)/g;

const WORD_RE = /[\p{L}\p{N}]+(?:['’-][\p{L}\p{N}]+)*/gu;

/**
 * Computes LaTeX-aware prose word count, character count, line count, and math block count.
 * Ignores comments, preamble (when `\begin{document}` is present), citations/labels/refs,
 * and command names while keeping prose inside formatting/heading braces.
 */
export function countLatexStats(source: string): LatexStats {
  const lines = source.length === 0 ? 1 : source.split("\n").length;

  // Strip unescaped % comments line-by-line.
  let text = source.replace(/(^|[^\\])%.*$/gm, "$1");

  // If this is a root document, skip the preamble and anything after \end{document}.
  const beginDoc = text.indexOf("\\begin{document}");
  if (beginDoc !== -1) {
    text = text.slice(beginDoc + "\\begin{document}".length);
    const endDoc = text.indexOf("\\end{document}");
    if (endDoc !== -1) text = text.slice(0, endDoc);
  }

  let mathBlocks = 0;
  text = text.replace(DISPLAY_MATH, () => {
    mathBlocks += 1;
    return " ";
  });
  text = text.replace(INLINE_MATH, () => {
    mathBlocks += 1;
    return " ";
  });

  // Preserve the human-readable link text of \href{url}{text}.
  text = text.replace(/\\href\{[^{}]*\}\{([^{}]*)\}/g, "$1");

  // Drop non-prose commands together with their arguments.
  text = text.replace(SKIP_ARG_COMMANDS, " ");

  // Strip remaining command names (\textbf, \section, etc.) and optional [...] args.
  text = text.replace(/\\[a-zA-Z@]+\*?(?:\[[^\]]*\])?/g, " ");
  // Unescape common LaTeX punctuation escapes (\%, \&, \_, \#).
  text = text.replace(/\\([%&_#$])/g, "$1");
  // Replace structural braces and ties with spaces.
  text = text.replace(/[{}~]/g, " ");

  const words = text.match(WORD_RE)?.length ?? 0;
  const normalized = text.replace(/\s+/g, " ").trim();

  return {
    words,
    chars: normalized.length,
    lines,
    mathBlocks,
  };
}

/**
 * Strips LaTeX markup, comments, preamble, and non-prose commands into clean,
 * paragraph-preserving plain text suitable for pasting into submission forms or notes.
 */
export function stripLatexToPlainText(source: string): string {
  // Strip unescaped % comments line-by-line.
  let text = source.replace(/(^|[^\\])%.*$/gm, "$1");

  // If this is a root document, skip the preamble and anything after \end{document}.
  const beginDoc = text.indexOf("\\begin{document}");
  if (beginDoc !== -1) {
    text = text.slice(beginDoc + "\\begin{document}".length);
    const endDoc = text.indexOf("\\end{document}");
    if (endDoc !== -1) text = text.slice(0, endDoc);
  }

  // Convert list items into clean plain-text bullets.
  text = text.replace(/^[ \t]*\\item(?:\[[^\]]*\])?[ \t]*/gm, "- ");

  // Preserve the human-readable link text of \href{url}{text}.
  text = text.replace(/\\href\{[^{}]*\}\{([^{}]*)\}/g, "$1");

  // Replace explicit LaTeX line breaks with newlines.
  text = text.replace(/\\\\(?:\[[^\]]*\])?/g, "\n");

  // Drop non-prose commands together with their arguments.
  text = text.replace(SKIP_ARG_COMMANDS, "");

  // Convert LaTeX quotes and dashes into readable typography.
  text = text.replace(/``/g, '"').replace(/''/g, '"');
  text = text.replace(/---/g, "—").replace(/--/g, "–");

  // Unescape common LaTeX punctuation escapes (\%, \&, \_, \#, \$).
  text = text.replace(/\\([%&_#$])/g, "$1");

  // Strip remaining command names (\textbf, \section, etc.) and optional [...] args.
  text = text.replace(/\\[a-zA-Z@]+\*?(?:\[[^\]]*\])?/g, "");

  // Remove structural braces and convert non-breaking ties (~) to spaces.
  text = text.replace(/[{}]/g, "").replace(/~/g, " ");

  // Normalize horizontal whitespace per line and collapse excessive blank lines.
  const lines = text.split("\n").map((line) =>
    line
      .replace(/[ \t]+/g, " ")
      .replace(/ +([.,;:!?])/g, "$1")
      .trim(),
  );
  return lines
    .join("\n")
    .replace(/\n{3,}/g, "\n\n")
    .trim();
}
