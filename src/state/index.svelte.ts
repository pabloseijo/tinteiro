import { untrack } from "svelte";
import type { ProjectIndex } from "../ipc/bindings/ProjectIndex";
import type { ProjectSnapshot } from "../ipc/bindings/ProjectSnapshot";
import type { TreeEntry } from "../ipc/bindings/TreeEntry";
import { getIndex } from "../ipc/projects";
import type { Buffer } from "./editor.svelte";
import { showError } from "./feedback.svelte";

const isSource = (file: string) => /\.(tex|ltx|bib)$/i.test(file);
function entries(tree: TreeEntry[]): TreeEntry[] {
  return tree.flatMap((entry) => (entry.is_dir ? entries(entry.children) : [entry]));
}

export function projectIndexFiles(project: ProjectSnapshot) {
  const all = entries(project.tree);
  return {
    sources: all.filter((entry) => isSource(entry.path)).map((entry) => entry.path),
    tex: all.filter((entry) => /\.(tex|ltx)$/i.test(entry.path)).map((entry) => entry.path),
    graphics: all.filter(({ kind }) => kind === "image" || kind === "pdf").map(({ path }) => path),
  };
}

let index = $state.raw<{
  project: string;
  files: ReturnType<typeof projectIndexFiles>;
  data?: ProjectIndex;
}>();

export function projectIndex(project: string) {
  return index?.project === project ? index : undefined;
}

export function clearProjectIndex(project: string): void {
  if (index?.project === project) index = undefined;
}

export function refreshProjectIndex(
  project: string,
  files: ReturnType<typeof projectIndexFiles>,
  buffers: Iterable<Buffer>,
): () => void {
  const drafts = [...buffers]
    .filter((buffer) => buffer.project === project && buffer.dirty && isSource(buffer.path))
    .map((buffer) => ({ file: buffer.path, doc: buffer.indexText }));
  index = { project, files, data: untrack(() => projectIndex(project)?.data) };
  let active = true;
  const timer = setTimeout(() => {
    void getIndex(
      project,
      files.sources,
      drafts.map(({ file, doc }) => ({ file, text: doc.toString() })),
    )
      .then((data) => {
        if (active) index = { project, files, data };
      })
      .catch((error: unknown) => {
        if (active) showError(error);
      });
  }, 180);
  return () => {
    active = false;
    clearTimeout(timer);
  };
}
