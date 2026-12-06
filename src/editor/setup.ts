import {
  autocompletion,
  closeBrackets,
  closeBracketsKeymap,
  type CompletionSource,
} from "@codemirror/autocomplete";
import { defaultKeymap, history, historyKeymap, indentWithTab } from "@codemirror/commands";
import {
  HighlightStyle,
  StreamLanguage,
  bracketMatching,
  foldGutter,
  foldKeymap,
  foldService,
  indentUnit,
  syntaxHighlighting,
} from "@codemirror/language";
import { stex } from "@codemirror/legacy-modes/mode/stex";
import { search, searchKeymap } from "@codemirror/search";
import { Compartment, EditorState, Prec, StateEffect, StateField } from "@codemirror/state";
import {
  EditorView,
  drawSelection,
  highlightActiveLine,
  highlightActiveLineGutter,
  keymap,
  lineNumbers,
} from "@codemirror/view";
import { tags } from "@lezer/highlight";

import { collabCursorsExtension } from "./collabCursors";
import { compileGutter } from "./compileGutter";
import { latexFormattingKeymap } from "./format";
import { mathHoverExtension } from "./mathHover";

type FoldLines = [number, number][];
export const setFoldLines = StateEffect.define<FoldLines>();
const folds = StateField.define({
  create: () => new Map<number, number>(),
  update(previous, tr) {
    for (const effect of tr.effects) {
      if (!effect.is(setFoldLines)) continue;
      const lines = new Map<number, number>();
      for (const [start, end] of effect.value) {
        lines.set(start, Math.max(lines.get(start) ?? 0, end));
      }
      return lines;
    }
    return tr.docChanged && previous.size ? new Map<number, number>() : previous;
  },
});

const latexFolding = [
  folds,
  foldService.of((state, from, to) => {
    const end = state.field(folds).get(state.doc.lineAt(from).number);
    return end ? { from: to, to: state.doc.line(end).to } : null;
  }),
  foldGutter({
    foldingChanged: ({ startState, state }) => startState.field(folds) !== state.field(folds),
  }),
];

const braceConfig = EditorState.languageData.of(() => [
  { closeBrackets: { brackets: ["{", "[", "("] } },
]);

/** Completes a standalone opening marker as its closing brace is typed. */
export function completeEnvironment(state: EditorState, from: number, to: number) {
  if (state.readOnly || from !== to || state.selection.ranges.length !== 1) return null;
  const line = state.doc.lineAt(from);
  const match = /^(\s*)\\begin[ \t]*\{([\w@.*:-]+)$/.exec(state.sliceDoc(line.from, from));
  if (!match) return null;
  const next = state.sliceDoc(from, from + 1);
  const after = next === "}" ? from + 1 : from;
  if (state.sliceDoc(after, line.to).trim()) return null;

  const [, indent, name] = match;
  const end = "\\end{" + name + "}";
  for (let number = line.number + 1; number <= state.doc.lines; number++) {
    const text = state.doc.line(number).text.trimStart();
    if (text.startsWith(end)) return null;
    if (text.startsWith("\\begin") || text.startsWith("\\end")) break;
  }
  return {
    changes: { from, to: line.to, insert: "}\n" + indent + "\n" + indent + end },
    selection: { anchor: from + 2 + indent!.length },
    scrollIntoView: true,
    userEvent: "input.type",
  };
}

const environments = Prec.high(
  EditorView.inputHandler.of((view, from, to, text) => {
    if (text !== "}" || view.composing) return false;
    const completion = completeEnvironment(view.state, from, to);
    if (!completion) return false;
    view.dispatch(completion);
    return true;
  }),
);

/** Continues or exits a LaTeX `\item` line when pressing Enter. */
export function continueListItem(state: EditorState) {
  if (state.readOnly || state.selection.ranges.length !== 1) return null;
  const sel = state.selection.main;
  if (!sel.empty) return null;
  const line = state.doc.lineAt(sel.head);
  const match = /^(\s*)(\\item(?:\[[^\]]*\])?)([ \t]*)(.*)$/.exec(line.text);
  if (!match) return null;
  const [, indent, token, space, body] = match;
  const prefixEnd = line.from + indent!.length + token!.length;
  if (sel.head < prefixEnd) return null;

  // Pressing Enter on an empty `\item ` clears the marker to exit the list cleanly.
  if (body!.trim() === "" && sel.head >= prefixEnd + space!.length) {
    return {
      changes: { from: line.from, to: line.to, insert: indent! },
      selection: { anchor: line.from + indent!.length },
      scrollIntoView: true,
      userEvent: "input",
    };
  }

  const insert = "\n" + indent! + "\\item ";
  return {
    changes: { from: sel.head, to: sel.head, insert },
    selection: { anchor: sel.head + insert.length },
    scrollIntoView: true,
    userEvent: "input",
  };
}

const listContinuation = Prec.high(
  keymap.of([
    {
      key: "Enter",
      run(view) {
        const spec = continueListItem(view.state);
        if (!spec) return false;
        view.dispatch(spec);
        return true;
      },
    },
  ]),
);

const referenceCommand = tags.special(tags.tagName);
const environmentCommand = tags.definition(tags.tagName);
const language = StreamLanguage.define({
  ...stex,
  tokenTable: { referenceCommand, environmentCommand },
  token(stream, state) {
    const tag = stex.token(stream, state);
    if (tag !== "tag") return tag;
    const token = stream.current();
    if (/^\\(?:begin|end)$/.test(token)) return "environmentCommand";
    if (/^\\(?:label|ref|eqref|cite|bibitem)$/.test(token)) return "referenceCommand";
    return tag;
  },
});

const latex = [
  language,
  syntaxHighlighting(
    HighlightStyle.define([
      { tag: tags.tagName, color: "var(--syntax-command)" },
      { tag: [environmentCommand, tags.atom], color: "var(--syntax-environment)" },
      {
        tag: [tags.keyword, tags.special(tags.variableName), tags.number],
        color: "var(--syntax-math)",
      },
      {
        tag: [referenceCommand, tags.string, tags.standard(tags.name)],
        color: "var(--syntax-reference)",
      },
      { tag: tags.bracket, color: "var(--syntax-punctuation)" },
      { tag: tags.comment, color: "var(--syntax-comment)" },
      { tag: tags.invalid, color: "var(--syntax-error)" },
    ]),
  ),
  latexFolding,
  environments,
  listContinuation,
  mathHoverExtension(),
];

export const phrases = new Compartment();
export const editing = new Compartment();
export const visual = new Compartment();
export const wrapping = new Compartment();

export function editingExtensions(readOnly: boolean) {
  return [EditorState.readOnly.of(readOnly), EditorView.editable.of(!readOnly)];
}

const theme = EditorView.theme({
  "&": { height: "100%", color: "var(--text)", backgroundColor: "var(--editor)" },
  ".cm-scroller": {
    fontFamily: '"JetBrains Mono", Consolas, monospace',
    fontSize: "var(--editor-font-size, 14px)",
    fontVariantLigatures: "none",
    lineHeight: "1.55",
  },
  ".cm-content": { caretColor: "var(--text)", padding: "10px 0" },
  ".cm-line": { padding: "0 8px" },
  "&.cm-focused": { outline: "none" },
  ".cm-cursor": { borderLeftColor: "var(--text)" },
  "&.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground, .cm-selectionBackground":
    {
      backgroundColor: "var(--selection)",
    },
  ".cm-gutters": {
    backgroundColor: "var(--editor)",
    color: "var(--text-muted)",
    borderRight: "1px solid var(--border)",
  },
  ".cm-activeLineGutter, .cm-foldPlaceholder": { backgroundColor: "var(--bg)" },
  ".cm-activeLine": {
    backgroundColor: "color-mix(in srgb, var(--text) 4%, transparent)",
  },
  "&.cm-focused .cm-matchingBracket": {
    backgroundColor: "color-mix(in srgb, var(--accent) 20%, transparent)",
    outline: "1px solid color-mix(in srgb, var(--accent) 55%, transparent)",
    borderRadius: "2px",
  },
  "&.cm-focused .cm-nonmatchingBracket": {
    backgroundColor: "color-mix(in srgb, var(--error) 22%, transparent)",
    outline: "1px solid var(--error)",
    borderRadius: "2px",
  },
  ".cm-panels, .cm-panel": { backgroundColor: "var(--panel)", color: "var(--text)" },
  ".cm-tooltip": {
    backgroundColor: "var(--editor)",
    color: "var(--text)",
    borderColor: "var(--border-strong)",
  },
  ".cm-tooltip-autocomplete > ul > li[aria-selected]": {
    backgroundColor: "var(--accent-soft)",
    color: "var(--text)",
  },
  ".cm-completionDetail": { color: "var(--text-muted)", fontStyle: "normal" },
  ".cm-search input, .cm-search button": {
    background: "var(--editor)",
    color: "var(--text)",
    border: "1px solid var(--border)",
  },
});

/** Builds the document state that belongs to a tab, independently of its view. */
export function createEditorState(
  text: string,
  tex: boolean,
  readOnly: boolean,
  completion?: CompletionSource,
) {
  return EditorState.create({
    doc: text,
    extensions: [
      theme,
      history(),
      compileGutter,
      collabCursorsExtension(),
      lineNumbers(),
      highlightActiveLine(),
      highlightActiveLineGutter(),
      bracketMatching(),
      drawSelection(),
      wrapping.of(EditorView.lineWrapping),
      search({ top: true }),
      phrases.of([]),
      editing.of(editingExtensions(readOnly)),
      visual.of([]),

      braceConfig,
      indentUnit.of("  "),
      closeBrackets(),
      keymap.of([
        ...(tex ? latexFormattingKeymap : []),
        ...closeBracketsKeymap,
        ...searchKeymap,
        ...foldKeymap,
        ...historyKeymap,
        ...defaultKeymap,
        indentWithTab,
      ]),
      tex ? latex : [],
      completion ? autocompletion({ override: [completion] }) : [],
    ],
  });
}
