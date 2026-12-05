import {
  addProjectTag,
  archiveProjects,
  deleteProjectsPermanently,
  deleteTrashedReference,
  getTrashState,
  listProjects,
  pinProject,
  removeProjectTag,
  restoreProjects,
  restoreTrashedReference,
  setTrashRetention,
  trashProjects,
} from "../ipc/projects";
import type { ProjectSummary } from "../ipc/bindings/ProjectSummary";
import type { TrashState } from "../ipc/bindings/TrashState";
import { showError } from "./feedback.svelte";
import {
  collectTags,
  filterAndSortProjects,
  trashedProjects,
  type Filter,
  type SortBy,
} from "./workspace";

export type { Filter, SortBy };

export const projects = $state<{
  list: ProjectSummary[];
  search: string;
  filter: Filter;
  tag: string | null;
  sort: SortBy;
  trash: TrashState;
}>({
  list: [],
  search: "",
  filter: "all",
  tag: null,
  sort: "modified",
  trash: { retention_days: 30, references: [] },
});

/** All unique tags currently used across non-trashed projects. */
export function allTags(): string[] {
  return collectTags(projects.list);
}

/** Projects currently in Tinteiro's Trash. */
export function allTrashedProjects(): ProjectSummary[] {
  return trashedProjects(projects.list);
}

/** The list as the screen shows it: filtered, narrowed by tag/search, and sorted. */
export function visibleProjects(): ProjectSummary[] {
  return filterAndSortProjects(projects.list, {
    filter: projects.filter,
    tag: projects.tag,
    search: projects.search,
    sort: projects.sort,
  });
}

export async function refreshProjects(): Promise<void> {
  try {
    const [list, trash] = await Promise.all([listProjects(), getTrashState()]);
    projects.list = list;
    projects.trash = trash;
  } catch (error) {
    showError(error);
  }
}

export async function togglePin(project: ProjectSummary): Promise<void> {
  try {
    await pinProject(project.path, !project.pinned);
  } catch (error) {
    showError(error);
  }
  await refreshProjects();
}

export async function removeFromList(project: ProjectSummary): Promise<void> {
  try {
    await trashProjects([project.path]);
  } catch (error) {
    showError(error);
  }
  await refreshProjects();
}

export async function restoreFromTrash(paths: string[]): Promise<void> {
  if (!paths.length) return;
  try {
    await restoreProjects(paths);
  } catch (error) {
    showError(error);
  }
  await refreshProjects();
}

export async function deletePermanently(paths: string[], deleteFolders: boolean): Promise<void> {
  if (!paths.length) return;
  try {
    await deleteProjectsPermanently(paths, deleteFolders);
  } catch (error) {
    showError(error);
  }
  await refreshProjects();
}

export async function updateTrashRetention(days: number | null): Promise<void> {
  try {
    projects.trash = await setTrashRetention(days);
  } catch (error) {
    showError(error);
  }
  await refreshProjects();
}

export async function restoreReferenceFromTrash(id: string): Promise<void> {
  try {
    await restoreTrashedReference(id);
  } catch (error) {
    showError(error);
  }
  await refreshProjects();
}

export async function deleteReferencePermanently(id: string): Promise<void> {
  try {
    await deleteTrashedReference(id);
  } catch (error) {
    showError(error);
  }
  await refreshProjects();
}

export async function setArchived(paths: string[], archived: boolean): Promise<void> {
  if (!paths.length) return;
  try {
    await archiveProjects(paths, archived);
  } catch (error) {
    showError(error);
  }
  await refreshProjects();
}

export async function addTag(paths: string[], tag: string): Promise<void> {
  if (!paths.length || !tag.trim()) return;
  try {
    await addProjectTag(paths, tag.trim());
  } catch (error) {
    showError(error);
  }
  await refreshProjects();
}

export async function removeTag(path: string, tag: string): Promise<void> {
  try {
    await removeProjectTag(path, tag);
  } catch (error) {
    showError(error);
  }
  await refreshProjects();
}
