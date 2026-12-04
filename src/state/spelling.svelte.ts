import type { SpellLanguage } from "../ipc/bindings/SpellLanguage";
import { spellAddWord, spellImport, spellInstalled } from "../ipc/editor";
import { showError } from "./feedback.svelte";

export const spellLanguages: SpellLanguage[] = ["en", "es", "gl"];
export const spell = $state<{
  project: string | null;
  language: SpellLanguage | "";
  available: boolean;
  revision: number;
}>({
  project: null,
  language: "",
  available: false,
  revision: 0,
});

const storage = (id: string) => `tinteiro.spell.${id}`;
let request = 0;

export function startSpelling(project: string): () => void {
  spell.project = project;
  let saved: SpellLanguage | "" = "";
  try {
    const stored = localStorage.getItem(storage(project));
    saved = spellLanguages.find((language) => language === stored) ?? "";
  } catch {
    // Keep spell checking off until a language is selected.
  }
  selectSpelling(saved);
  return () => {
    request++;
    spell.project = null;
    spell.available = false;
  };
}

export function selectSpelling(language: SpellLanguage | ""): void {
  spell.language = language;
  spell.available = false;
  const project = spell.project;
  const ticket = ++request;
  if (!project) return;
  try {
    localStorage.setItem(storage(project), language);
  } catch {
    // The setting still applies in this window.
  }
  if (language) {
    void spellInstalled(language)
      .then((available) => {
        if (ticket === request) spell.available = available;
      })
      .catch((error: unknown) => {
        if (ticket === request) showError(error);
      });
  }
}

export async function importSpelling(language: SpellLanguage, path: string): Promise<void> {
  await spellImport(language, path);
  if (spell.language === language && spell.project) {
    spell.available = true;
    spell.revision++;
  }
}

export async function addSpellingWord(project: string, word: string): Promise<void> {
  await spellAddWord(project, word);
  if (spell.project === project) spell.revision++;
}
