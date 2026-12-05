import { describe, expect, it } from "vitest";
import type { ProjectSummary } from "../ipc/bindings/ProjectSummary";
import { collectTags, filterAndSortProjects } from "./workspace";

function makeProject(
  partial: Partial<ProjectSummary> & { name: string; path: string },
): ProjectSummary {
  return {
    main_file: "main.tex",
    pinned: false,
    archived: false,
    tags: [],
    origin: null,
    last_opened: 100,
    last_modified: 100,
    trashed_at: null,
    exists: true,
    ...partial,
  };
}

describe("workspace filtering and sorting", () => {
  const items: ProjectSummary[] = [
    makeProject({
      name: "Beta",
      path: "/b",
      tags: ["Thesis"],
      origin: "shared",
      last_modified: 200,
    }),
    makeProject({
      name: "Alpha",
      path: "/a",
      pinned: true,
      tags: ["Paper", "thesis"],
      last_modified: 150,
    }),
    makeProject({
      name: "Old",
      path: "/old",
      archived: true,
      tags: ["ArchiveTag"],
      last_modified: 500,
    }),
    makeProject({
      name: "Deleted",
      path: "/del",
      trashed_at: 999,
      tags: ["GoneTag"],
      last_modified: 600,
    }),
  ];

  it("collects unique tags case-insensitively and sorts them", () => {
    expect(collectTags(items)).toEqual(["ArchiveTag", "Paper", "Thesis"]);
  });

  it("separates archived from active projects and supports tag + search filtering", () => {
    const active = filterAndSortProjects(items, {
      filter: "all",
      tag: null,
      search: "",
      sort: "modified",
    });
    expect(active.map((p) => p.name)).toEqual(["Beta", "Alpha"]);

    const archived = filterAndSortProjects(items, {
      filter: "archived",
      tag: null,
      search: "",
      sort: "modified",
    });
    expect(archived.map((p) => p.name)).toEqual(["Old"]);

    const byTag = filterAndSortProjects(items, {
      filter: "all",
      tag: "paper",
      search: "",
      sort: "title",
    });
    expect(byTag.map((p) => p.name)).toEqual(["Alpha"]);

    const bySearchTag = filterAndSortProjects(items, {
      filter: "all",
      tag: null,
      search: "thesis",
      sort: "title",
    });
    expect(bySearchTag.map((p) => p.name)).toEqual(["Alpha", "Beta"]);

    const trashed = filterAndSortProjects(items, {
      filter: "trash",
      tag: null,
      search: "",
      sort: "modified",
    });
    expect(trashed.map((p) => p.name)).toEqual(["Deleted"]);

    const shared = filterAndSortProjects(items, {
      filter: "shared",
      tag: null,
      search: "",
      sort: "modified",
    });
    expect(shared.map((p) => p.name)).toEqual(["Beta"]);
  });
});
