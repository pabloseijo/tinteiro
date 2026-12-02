import { invoke } from "@tauri-apps/api/core";
import type { JournalEntry } from "./bindings/JournalEntry";
import type { RelPath } from "./bindings/RelPath";

export function journalWrite(id: string, rel: RelPath, text: string): Promise<void> {
  return invoke("journal_write", { id, rel, text });
}

export function recoverJournal(id: string): Promise<JournalEntry[]> {
  return invoke("recover_journal", { id });
}

/** Discards one file's entry, or every entry of the project when `rel` is omitted. */
export function discardJournal(id: string, rel?: RelPath): Promise<void> {
  return invoke("discard_journal", { id, rel: rel ?? null });
}
