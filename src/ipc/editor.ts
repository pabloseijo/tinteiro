import { invoke } from "@tauri-apps/api/core";
import type { Misspelling } from "./bindings/Misspelling";
import type { SpellLanguage } from "./bindings/SpellLanguage";

/** Inclusive 1-based line pairs from the core LaTeX scanner. */
export function latexFolds(text: string): Promise<[number, number][]> {
  return invoke("latex_folds", { text });
}

export const spellInstalled = (language: SpellLanguage): Promise<boolean> =>
  invoke("spell_installed", { language });
export const spellImport = (language: SpellLanguage, aff: string): Promise<void> =>
  invoke("spell_import", { language, aff });
export const spellCheck = (
  id: string,
  language: SpellLanguage,
  text: string,
): Promise<Misspelling[]> => invoke("spell_check", { id, language, text });
export const spellSuggest = (language: SpellLanguage, word: string): Promise<string[]> =>
  invoke("spell_suggest", { language, word });
export const spellAddWord = (id: string, word: string): Promise<void> =>
  invoke("spell_add_word", { id, word });
