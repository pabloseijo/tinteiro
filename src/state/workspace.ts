import type { ProjectSummary } from "../ipc/bindings/ProjectSummary";

export type Filter =
  "all" | "recent" | "pinned" | "shared" | "templates" | "archived" | "library" | "trash";
export type SortBy = "modified" | "title";

const RECENT_COUNT = 10;

export function collectTags(list: readonly ProjectSummary[]): string[] {
  const seen = new Map<string, string>();
  for (const project of list) {
    if (project.trashed_at !== null) continue;
    for (const tag of project.tags) {
      const key = tag.toLowerCase();
      if (!seen.has(key)) seen.set(key, tag);
    }
  }
  return [...seen.values()].sort((a, b) => a.localeCompare(b, undefined, { sensitivity: "base" }));
}

export function trashedProjects(list: readonly ProjectSummary[]): ProjectSummary[] {
  return list
    .filter((project) => project.trashed_at !== null)
    .sort((a, b) => (b.trashed_at ?? 0) - (a.trashed_at ?? 0));
}

export function projectTimestamp(project: ProjectSummary): number {
  return Math.max(project.last_modified, project.last_opened);
}

export function filterAndSortProjects(
  list: readonly ProjectSummary[],
  options: {
    filter: Filter;
    tag: string | null;
    search: string;
    sort: SortBy;
  },
): ProjectSummary[] {
  if (options.filter === "trash") {
    return trashedProjects(list);
  }

  let shown = list.filter((project) => {
    if (project.trashed_at !== null) return false;
    return options.filter === "archived" ? project.archived : !project.archived;
  });

  if (options.filter === "pinned") {
    shown = shown.filter((project) => project.pinned);
  }
  if (options.filter === "shared") {
    shown = shown.filter((project) => project.origin === "shared");
  }
  if (options.tag) {
    const wanted = options.tag.toLowerCase();
    shown = shown.filter((project) => project.tags.some((t) => t.toLowerCase() === wanted));
  }

  const needle = options.search.trim().toLowerCase();
  if (needle) {
    shown = shown.filter((project) => {
      const haystack = `${project.name} ${project.path} ${project.tags.join(" ")}`.toLowerCase();
      return haystack.includes(needle);
    });
  }

  shown = [...shown].sort((a, b) => {
    if (options.sort === "title") {
      return a.name.localeCompare(b.name, undefined, { sensitivity: "base" });
    }
    const diff = projectTimestamp(b) - projectTimestamp(a);
    if (diff !== 0) return diff;
    return a.name.localeCompare(b.name, undefined, { sensitivity: "base" });
  });

  if (options.filter === "recent") {
    return shown.slice(0, RECENT_COUNT);
  }
  return shown;
}
