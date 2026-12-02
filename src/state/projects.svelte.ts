import { forgetProject, listProjects, pinProject } from "../ipc/projects";
import type { ProjectSummary } from "../ipc/bindings/ProjectSummary";
import { showError } from "./feedback.svelte";

export type Filter = "all" | "recent" | "pinned";

const RECENT_COUNT = 10;

export const projects = $state<{ list: ProjectSummary[]; search: string; filter: Filter }>({
  list: [],
  search: "",
  filter: "all",
});

/** The list as the screen shows it: filtered, then narrowed by the search text. */
export function visibleProjects(): ProjectSummary[] {
  let shown = projects.list;
  if (projects.filter === "pinned") shown = shown.filter((project) => project.pinned);
  if (projects.filter === "recent") {
    shown = [...shown].sort((a, b) => b.last_opened - a.last_opened).slice(0, RECENT_COUNT);
  }
  const needle = projects.search.trim().toLowerCase();
  if (!needle) return shown;
  return shown.filter((project) =>
    `${project.name} ${project.path}`.toLowerCase().includes(needle),
  );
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
