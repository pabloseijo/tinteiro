import { invoke } from "@tauri-apps/api/core";
import type { IndexDraft } from "./bindings/IndexDraft";
import type { ProjectIndex } from "./bindings/ProjectIndex";
import type { ProjectSnapshot } from "./bindings/ProjectSnapshot";
import type { ProjectSummary } from "./bindings/ProjectSummary";
import type { RelPath } from "./bindings/RelPath";
import type { TemplateInfo } from "./bindings/TemplateInfo";
import type { TrashState } from "./bindings/TrashState";
import type { TrashedReference } from "./bindings/TrashedReference";

export function listProjects(): Promise<ProjectSummary[]> {
  return invoke("list_projects");
}

export function openProject(path: string): Promise<ProjectSnapshot> {
  return invoke("open_project", { path });
}

export function closeProject(id: string): Promise<void> {
  return invoke("close_project", { id });
}

export function forgetProject(path: string): Promise<void> {
  return invoke("forget_project", { path });
}

export function pinProject(path: string, pinned: boolean): Promise<void> {
  return invoke("pin_project", { path, pinned });
}

export function setMainFile(id: string, rel: RelPath): Promise<void> {
  return invoke("set_main_file", { id, rel });
}

export function getIndex(
  id: string,
  files: RelPath[],
  drafts: IndexDraft[],
): Promise<ProjectIndex> {
  return invoke("get_index", { id, files, drafts });
}

export function listTemplates(): Promise<TemplateInfo[]> {
  return invoke("list_templates");
}

export function importTemplate(source: string, name: string): Promise<TemplateInfo> {
  return invoke("import_template", { source, name });
}

export function createFromTemplate(
  templateId: string,
  destination: string,
): Promise<ProjectSnapshot> {
  return invoke("create_from_template", { templateId, destination });
}

export function exportPdf(id: string, compile: number, destination: string): Promise<void> {
  return invoke("export_pdf", { id, compile, destination });
}

export function exportOutputs(id: string, compile: number, destination: string): Promise<void> {
  return invoke("export_outputs", { id, compile, destination });
}

export function exportZip(id: string, destination: string): Promise<void> {
  return invoke("export_zip", { id, destination });
}

export function importZip(zipPath: string, destination: string): Promise<ProjectSnapshot> {
  return invoke("import_zip", { zipPath, destination });
}

export function scanForProjects(root: string, maxDepth = 4): Promise<ProjectSummary[]> {
  return invoke("scan_for_projects", { root, maxDepth });
}

export function addProjects(paths: string[]): Promise<void> {
  return invoke("add_projects", { paths });
}

export function archiveProjects(paths: string[], archived: boolean): Promise<void> {
  return invoke("archive_projects", { paths, archived });
}

export function addProjectTag(paths: string[], tag: string): Promise<void> {
  return invoke("add_project_tag", { paths, tag });
}

export function removeProjectTag(path: string, tag: string): Promise<void> {
  return invoke("remove_project_tag", { path, tag });
}

export function duplicateProject(path: string, destination: string): Promise<ProjectSummary> {
  return invoke("duplicate_project", { path, destination });
}

export function exportProjectZip(path: string, destination: string): Promise<void> {
  return invoke("export_project_zip", { path, destination });
}

export function exportProjectPdf(path: string, destination: string): Promise<void> {
  return invoke("export_project_pdf", { path, destination });
}

export function trashProjects(paths: string[]): Promise<void> {
  return invoke("trash_projects", { paths });
}

export function restoreProjects(paths: string[]): Promise<void> {
  return invoke("restore_projects", { paths });
}

export function deleteProjectsPermanently(paths: string[], deleteFolders: boolean): Promise<void> {
  return invoke("delete_projects_permanently", { paths, deleteFolders });
}

export function getTrashState(): Promise<TrashState> {
  return invoke("get_trash_state");
}

export function setTrashRetention(days: number | null): Promise<TrashState> {
  return invoke("set_trash_retention", { days });
}

export function restoreTrashedReference(id: string): Promise<TrashedReference | null> {
  return invoke("restore_trashed_reference", { id });
}

export function deleteTrashedReference(id: string): Promise<void> {
  return invoke("delete_trashed_reference", { id });
}
