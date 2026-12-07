import type { EditorState, TransactionSpec } from "@codemirror/state";

interface DelimPairDef {
  open: string;
  close: string;
}

const DELIM_PAIRS: DelimPairDef[] = [
  { open: "(", close: ")" },
  { open: "[", close: "]" },
  { open: "\\{", close: "\\}" },
  { open: "\\langle", close: "\\rangle" },
  { open: "\\lvert", close: "\\rvert" },
  { open: "\\lVert", close: "\\rVert" },
  { open: "\\lfloor", close: "\\rfloor" },
  { open: "\\lceil", close: "\\rceil" },
];

const SIZE_CYCLE: ReadonlyArray<{ openPrefix: string; closePrefix: string }> = [
  { openPrefix: "", closePrefix: "" },
  { openPrefix: "\\left", closePrefix: "\\right" },
  { openPrefix: "\\bigl", closePrefix: "\\bigr" },
  { openPrefix: "\\Bigl", closePrefix: "\\Bigr" },
  { openPrefix: "\\biggl", closePrefix: "\\biggr" },
  { openPrefix: "\\Biggl", closePrefix: "\\Biggr" },
];

const OPEN_BY_CLOSE = new Map(DELIM_PAIRS.map((p) => [p.close, p.open]));

const TOKEN_RE =
  /(?:\\(left|right|Biggl|Biggr|Bigg|biggl|biggr|bigg|Bigl|Bigr|Big|bigl|bigr|big)\s*)?(\\\{|\\\}|\\langle|\\rangle|\\lvert|\\rvert|\\lVert|\\rVert|\\lfloor|\\rfloor|\\lceil|\\rceil|[()[\]])/g;

interface DelimToken {
  from: number;
  to: number;
  prefix: string;
  delim: string;
  isOpen: boolean;
}

interface MatchedDelimPair {
  open: DelimToken;
  close: DelimToken;
}

function prefixToCycleIndex(prefix: string): number {
  switch (prefix) {
    case "":
      return 0;
    case "left":
    case "right":
      return 1;
    case "big":
    case "bigl":
    case "bigr":
      return 2;
    case "Big":
    case "Bigl":
    case "Bigr":
      return 3;
    case "bigg":
    case "biggl":
    case "biggr":
      return 4;
    case "Bigg":
    case "Biggl":
    case "Biggr":
      return 5;
    default:
      return 0;
  }
}

function findInnermostDelimPair(text: string, pos: number): MatchedDelimPair | null {
  TOKEN_RE.lastIndex = 0;
  const openSet = new Set(DELIM_PAIRS.map((p) => p.open));
  const stack: DelimToken[] = [];
  let best: MatchedDelimPair | null = null;

  let match: RegExpExecArray | null;
  while ((match = TOKEN_RE.exec(text)) !== null) {
    const from = match.index;
    const to = from + match[0].length;
    const prefix = match[1] ?? "";
    const delim = match[2]!;

    // Ignore escaped parentheses/brackets like \( \) \[ \] (those are math delimiters).
    if (!prefix && (delim === "(" || delim === ")" || delim === "[" || delim === "]")) {
      let backslashes = 0;
      for (let i = from - 1; i >= 0 && text[i] === "\\"; i--) backslashes++;
      if (backslashes % 2 === 1) continue;
    }

    const isOpen = openSet.has(delim);
    const token: DelimToken = { from, to, prefix, delim, isOpen };

    if (isOpen) {
      stack.push(token);
    } else {
      const expectedOpen = OPEN_BY_CLOSE.get(delim);
      if (!expectedOpen) continue;
      for (let i = stack.length - 1; i >= 0; i--) {
        if (stack[i]!.delim === expectedOpen) {
          const open = stack.splice(i, 1)[0]!;
          if (open.from <= pos && pos <= to) {
            if (!best || open.from > best.open.from) {
              best = { open, close: token };
            }
          }
          break;
        }
      }
    }
  }

  return best;
}

/**
 * Cycles the sizing of the innermost matched LaTeX delimiter pair enclosing the cursor:
 * plain → `\left`/`\right` → `\bigl`/`\bigr` → `\Bigl`/`\Bigr` → `\biggl`/`\biggr` → `\Biggl`/`\Biggr` → plain.
 */
export function cycleLatexDelimiters(state: EditorState): TransactionSpec | null {
  if (state.readOnly) return null;
  const pos = state.selection.main.head;
  const docText = state.doc.toString();
  const pair = findInnermostDelimPair(docText, pos);
  if (!pair) return null;

  const currentIdx = prefixToCycleIndex(pair.open.prefix);
  const next = SIZE_CYCLE[(currentIdx + 1) % SIZE_CYCLE.length]!;

  const openInsert = `${next.openPrefix}${pair.open.delim}`;
  const closeInsert = `${next.closePrefix}${pair.close.delim}`;

  return {
    changes: [
      { from: pair.open.from, to: pair.open.to, insert: openInsert },
      { from: pair.close.from, to: pair.close.to, insert: closeInsert },
    ],
    userEvent: "input",
  };
}
