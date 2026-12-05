import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { FileContent } from "./bindings/FileContent";
import type { FsChanged } from "./bindings/FsChanged";
import type { RelPath } from "./bindings/RelPath";
import type { Revision } from "./bindings/Revision";
import type { SearchPreview } from "./bindings/SearchPreview";
import type { SearchQuery } from "./bindings/SearchQuery";
import type { TreeEntry } from "./bindings/TreeEntry";

export function readFile(id: string, rel: RelPath): Promise<FileContent> {
  return invoke("read_file", { id, rel });
}

export async function readBinary(id: string, rel: RelPath): Promise<ArrayBuffer> {
  return invoke<ArrayBuffer>("read_binary", { id, rel });
}

/** Fails with an `AppError` whose code is `conflict` when the file changed on disk. */
export function writeFile(
  id: string,
  rel: RelPath,
  text: string,
  expectedRevision: Revision,
): Promise<Revision> {
  return invoke("write_file", { id, rel, text, expectedRevision });
}

export function createFile(id: string, rel: RelPath): Promise<TreeEntry> {
  return invoke("create_file", { id, rel });
}

export function previewProjectSearch(id: string, query: SearchQuery): Promise<SearchPreview> {
  return invoke("preview_project_search", { id, query });
}

export function applyProjectSearch(
  id: string,
  preview: number | null,
  protectedFiles: RelPath[],
): Promise<RelPath[]> {
  return invoke("apply_project_search", { id, preview, protected: protectedFiles });
}

export function createDir(id: string, rel: RelPath): Promise<TreeEntry> {
  return invoke("create_dir", { id, rel });
}

export function renameEntry(id: string, rel: RelPath, newName: string): Promise<TreeEntry> {
  return invoke("rename_entry", { id, rel, newName });
}

/** `newParent` is the destination folder, or `null` for the project root. */
export function moveEntry(id: string, rel: RelPath, newParent: RelPath | null): Promise<TreeEntry> {
  return invoke("move_entry", { id, rel, newParent });
}

export function trashEntry(id: string, rel: RelPath): Promise<void> {
  return invoke("trash_entry", { id, rel });
}

export function importFiles(
  id: string,
  folder: RelPath | null,
  sources: string[],
): Promise<TreeEntry[]> {
  return invoke("import_files", { id, folder, sources });
}

export function saveBinary(id: string, rel: RelPath, bytes: Uint8Array): Promise<TreeEntry> {
  return invoke("save_binary", { id, rel, bytes: Array.from(bytes) });
}

export function onFsChanged(handler: (event: FsChanged) => void): Promise<UnlistenFn> {
  return listen<FsChanged>("fs:changed", (event) => handler(event.payload));
}
