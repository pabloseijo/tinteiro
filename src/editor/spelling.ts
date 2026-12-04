import { StateEffect, StateField } from "@codemirror/state";
import { Decoration, EditorView, closeHoverTooltips, hoverTooltip } from "@codemirror/view";
import { t } from "../i18n/index.svelte";
import type { Misspelling } from "../ipc/bindings/Misspelling";
import { spellSuggest } from "../ipc/editor";
import { showError } from "../state/feedback.svelte";
import { addSpellingWord, spell } from "../state/spelling.svelte";

export const setMisspellings = StateEffect.define<Misspelling[]>();
const mark = Decoration.mark({ class: "cm-misspelling" });
const misspellings = StateField.define<Misspelling[]>({
  create: () => [],
  update(previous, transaction) {
    for (const effect of transaction.effects) if (effect.is(setMisspellings)) return effect.value;
    return transaction.docChanged ? [] : previous;
  },
  provide: (field) =>
    EditorView.decorations.from(field, (items) =>
      Decoration.set(items.map(({ from, to }) => mark.range(from, to))),
    ),
});

export function spellingExtension(project: string) {
  return [
    misspellings,
    hoverTooltip(
      async (view, pos, side) => {
        const language = spell.language;
        if (!language || !spell.available || spell.project !== project) return null;
        const ranges = view.state.field(misspellings);
        const range = ranges.find(
          ({ from, to }) =>
            (from < pos && pos < to) || (pos === from && side > 0) || (pos === to && side < 0),
        );
        if (!range) return null;
        const { from, to } = range;
        const doc = view.state.doc;
        const word = doc.sliceString(from, to);
        const suggestions = await spellSuggest(language, word).catch(() => []);
        if (ranges !== view.state.field(misspellings) || language !== spell.language) return null;
        return {
          pos: from,
          end: to,
          above: true,
          create(target) {
            const dom = document.createElement("div");
            dom.className = "cm-spelling-actions";
            const button = (label: string, action: () => void) => {
              const element = document.createElement("button");
              element.type = "button";
              element.textContent = label;
              element.onclick = action;
              dom.append(element);
            };
            if (!target.state.readOnly) {
              for (const suggestion of suggestions)
                button(suggestion, () => {
                  if (target.state.doc === doc && !target.state.readOnly) {
                    target.dispatch({
                      changes: { from, to, insert: suggestion },
                      effects: closeHoverTooltips,
                    });
                    target.focus();
                  }
                });
            }
            button(t("spell.addWord"), () => {
              if (target.state.doc !== doc || spell.project !== project) return;
              target.dispatch({ effects: closeHoverTooltips });
              void addSpellingWord(project, word).catch(showError);
            });
            return { dom };
          },
        };
      },
      { hideOnChange: true },
    ),
  ];
}
