import { invoke } from "@tauri-apps/api/core";
import type { LibraryReference } from "./bindings/LibraryReference";
import type { LibraryState } from "./bindings/LibraryState";
import type { RelPath } from "./bindings/RelPath";

export function libraryList(): Promise<LibraryState> {
  return invoke("library_list");
}

export function libraryAddBibtex(bibtex: string): Promise<LibraryReference[]> {
  return invoke("library_add_bibtex", { bibtex });
}

export function libraryImportBibtex(path: string): Promise<LibraryReference[]> {
  return invoke("library_import_bibtex", { path });
}

export function libraryExportBibtex(destination: string): Promise<void> {
  return invoke("library_export_bibtex", { destination });
}

export function libraryRemove(id: string): Promise<void> {
  return invoke("library_remove", { id });
}

export function librarySetZoteroPath(path: string | null): Promise<LibraryState> {
  return invoke("library_set_zotero_path", { path });
}

export function libraryRefreshZotero(): Promise<LibraryState> {
  return invoke("library_refresh_zotero");
}

export function libraryEnsureProjectEntry(
  projectId: string,
  bibRel: RelPath,
  referenceId: string,
): Promise<string> {
  return invoke("library_ensure_project_entry", { projectId, bibRel, referenceId });
}

export function libraryFetchDoi(doi: string): Promise<string> {
  return invoke("library_fetch_doi", { doi });
}
