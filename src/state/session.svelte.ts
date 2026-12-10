import { SvelteSet } from "svelte/reactivity";
import type { ProjectSnapshot } from "../ipc/bindings/ProjectSnapshot";
import type { RelPath } from "../ipc/bindings/RelPath";
import type { TreeEntry } from "../ipc/bindings/TreeEntry";
import * as files from "../ipc/files";
import * as projectsIpc from "../ipc/projects";
import { t } from "../i18n/index.svelte";
import { confirmAction, promptText, showError } from "./feedback.svelte";
import { closeForFileOperation, openSource, startEditor, stopEditor } from "./editor.svelte";
import { refreshProjects } from "./projects.svelte";

/** The open project, its folders that are expanded, and the selected entry. */
export const session = $state<{ project: ProjectSnapshot | null; selected: RelPath | null }>({
  project: null,
  selected: null,
});
export const expanded = new SvelteSet<RelPath>();

/** Counts opens and closes, so an answer that arrives after a newer one is dropped. */
let latest = 0;

const has = (entries: TreeEntry[], path: RelPath): boolean =>
  entries.some((entry) => entry.path === path || (entry.is_dir && has(entry.children, path)));

export async function openProject(path: string): Promise<void> {
  const mine = ++latest;
  try {
    const opened = await projectsIpc.openProject(path);
    if (mine !== latest) return;
    const fresh = session.project?.id !== opened.id;
    if (fresh) {
      startEditor(opened.id);
      expanded.clear();
      session.selected = null;
    }
    session.project = opened;
    // Renames, moves and outside changes can leave paths that no longer exist.
    for (const folder of expanded) if (!has(opened.tree, folder)) expanded.delete(folder);
    if (session.selected && !has(opened.tree, session.selected)) session.selected = null;
    // An empty editor says nothing; start on the document that gets compiled.
    if (fresh && opened.main_file) await openSource(opened.main_file);
  } catch (error) {
    showError(error);
  }
}

export async function closeProject(): Promise<void> {
  if (!(await stopEditor())) return;
  latest++;
  const project = session.project;
  session.project = null;
  if (project) await projectsIpc.closeProject(project.id).catch(showError);
  await refreshProjects();
}

/** Opening an open project again returns a fresh tree, so this is also how the tree refreshes. */
export async function reloadTree(): Promise<void> {
  if (session.project) await openProject(session.project.root);
}

/** Runs a file operation, then shows its result in the tree or the error it raised. */
async function run(operation: (id: string) => Promise<unknown>): Promise<boolean> {
  if (!session.project) return false;
  try {
    await operation(session.project.id);
    await reloadTree();
    return true;
  } catch (error) {
    showError(error);
    return false;
  }
}

const join = (parent: RelPath | null, name: string): RelPath =>
  parent ? `${parent}/${name}` : name;

async function create(parent: RelPath | null, kind: "file" | "folder"): Promise<void> {
  const name = await promptText(
    t(kind === "file" ? "dialog.newFile" : "dialog.newFolder"),
    t("dialog.create"),
  );
  if (!name) return;
  const rel = join(parent, name);
  const made = await run((id) =>
    kind === "file" ? files.createFile(id, rel) : files.createDir(id, rel),
  );
  if (made) {
    if (parent) expanded.add(parent);
    session.selected = rel;
  }
}

export const newFile = (parent: RelPath | null) => create(parent, "file");
export const newFolder = (parent: RelPath | null) => create(parent, "folder");

export async function renameEntry(entry: TreeEntry): Promise<void> {
  const name = await promptText(t("dialog.rename"), t("dialog.rename"), entry.name);
  if (!name || name === entry.name || !closeForFileOperation(entry.path)) return;
  await run(async (id) => {
    const renamed = await files.renameEntry(id, entry.path, name);
    if (session.selected === entry.path) session.selected = renamed.path;
  });
}

export async function trashEntry(entry: TreeEntry): Promise<void> {
  const confirmed = await confirmAction(
    t("dialog.trash.title"),
    t("dialog.trash.message", { name: entry.name }),
    t("tree.trash"),
  );
  if (!confirmed || !closeForFileOperation(entry.path)) return;
  await run(async (id) => {
    await files.trashEntry(id, entry.path);
    if (session.selected === entry.path) session.selected = null;
  });
}

export const moveEntry = (rel: RelPath, parent: RelPath | null) =>
  closeForFileOperation(rel) && run((id) => files.moveEntry(id, rel, parent));

export const setMainFile = (rel: RelPath) => run((id) => projectsIpc.setMainFile(id, rel));
