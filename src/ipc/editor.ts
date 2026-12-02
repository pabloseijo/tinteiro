import { invoke } from "@tauri-apps/api/core";

/** Inclusive 1-based line pairs from the core LaTeX scanner. */
export function latexFolds(text: string): Promise<[number, number][]> {
  return invoke("latex_folds", { text });
}
