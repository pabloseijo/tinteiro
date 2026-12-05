import {
  addProjectTag,
  archiveProjects,
  forgetProject,
  listProjects,
  pinProject,
  removeProjectTag,
} from "../ipc/projects";
import type { ProjectSummary } from "../ipc/bindings/ProjectSummary";
import { showError } from "./feedback.svelte";
import { collectTags, filterAndSortProjects, type Filter, type SortBy } from "./workspace";

export type { Filter, SortBy };

export const projects = $state<{
  list: ProjectSummary[];
  search: string;
  filter: Filter;
  tag: string | null;
  sort: SortBy;
}>({
  list: [],
  search: "",
  filter: "all",
  tag: null,
  sort: "modified",
});

/** All unique tags currently used across projects. */
export function allTags(): string[] {
  return collectTags(projects.list);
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
    projects.list = await listProjects();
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
    await forgetProject(project.path);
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
