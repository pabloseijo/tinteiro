import { StateEffect, Transaction, type EditorState, type Text } from "@codemirror/state";
import { SvelteMap } from "svelte/reactivity";
import { createEditorState, setFoldLines } from "../editor/setup";
import { citeHoverExtension } from "../editor/citeHover";
import { latexCompletion } from "../editor/completion";
import { figurePreview } from "../editor/figurePreview";
import { refDiagnosticsExtension } from "../editor/refDiagnostics";
import { refNavigationExtension } from "../editor/refHover";
import { spellingExtension } from "../editor/spelling";
import { t } from "../i18n/index.svelte";
import type { FileContent } from "../ipc/bindings/FileContent";
import type { FsChanged } from "../ipc/bindings/FsChanged";
import type { JournalEntry } from "../ipc/bindings/JournalEntry";
import type { RelPath } from "../ipc/bindings/RelPath";
import type { TreeEntry } from "../ipc/bindings/TreeEntry";
import { latexFolds } from "../ipc/editor";
import { createFile, readFile, writeFile } from "../ipc/files";
import { discardJournal, journalWrite, recoverJournal } from "../ipc/journal";
import { cancelDialog, confirmAction, showError } from "./feedback.svelte";
import { projectIndex } from "./index.svelte";

const autosaveKey = "tinteiro.autosave";
function readAutosave(): boolean {
  try {
    return localStorage.getItem(autosaveKey) !== "off";
  } catch {
    return true;
  }
}
export const editorSettings = $state({ autosave: readAutosave() });

export function toggleAutosave(): void {
  editorSettings.autosave = !editorSettings.autosave;
  try {
    localStorage.setItem(autosaveKey, editorSettings.autosave ? "on" : "off");
  } catch {
    // The setting still applies in this window.
  }
  for (const buffer of buffers.values()) buffer.scheduleSave();
}

function code(error: unknown): unknown {
  return (error as { code?: unknown } | null)?.code;
}

const isLatex = (path: RelPath) => /\.(tex|sty|cls|bib|bst|ltx)$/i.test(path);

/** One open file, with its history, selection and scroll independent of its view. */
export class Buffer {
  jumpLine = $state<number | null>(null);
  state: EditorState;
  publishReload?: () => void;
  dirty = $state(false);
  locked = $state(false);
  readOnly = $state(false);
  conflict: FileContent | null | undefined = $state.raw(undefined);
  scroll = { left: 0, top: 0 };
  publishFolds?: (lines: [number, number][]) => void;
  private saved: Text | null;
  private docVersion = $state(0);
  private revision: string | null;
  private journalled: Text | null = null;
  private queue = Promise.resolve();
  private saveTimer?: ReturnType<typeof setTimeout>;
  private foldTimer?: ReturnType<typeof setTimeout>;
  private journalTimer: ReturnType<typeof setInterval>;
  private journalPending = false;
  private disposed = false;

  constructor(
    readonly project: string,
    readonly path: RelPath,
    disk: FileContent | null,
  ) {
    this.readOnly = disk?.read_only ?? false;
    this.state = this.createState(disk?.text ?? "");
    this.saved = disk ? this.state.doc : null;
    this.revision = disk?.revision ?? null;
    this.journalTimer = setInterval(() => {
      if (this.journalPending || !this.dirty || this.journalled === this.state.doc) return;
      this.journalPending = true;
      void this.run(() => this.writeJournal()).finally(() => (this.journalPending = false));
    }, 1000);
    this.scheduleFolds(0);
  }

  get name(): string {
    return this.path.split("/").at(-1) ?? this.path;
  }

  private createState(text: string): EditorState {
    const source = /\.(tex|ltx|sty|cls)$/i.test(this.path)
      ? latexCompletion(() => {
          const index = projectIndex(this.project);
          return {
            labels: index?.data?.labels ?? [],
            bibliography: index?.data?.bibliography ?? [],
            tex: index?.files.tex ?? [],
            graphics: index?.files.graphics ?? [],
          };
        })
      : undefined;
    const state = createEditorState(text, isLatex(this.path), this.readOnly, source);
    if (!/\.(tex|ltx)$/i.test(this.path)) return state;
    return state.update({
      effects: StateEffect.appendConfig.of([
        spellingExtension(this.project),
        figurePreview(this.project),
        citeHoverExtension(() => projectIndex(this.project)?.data?.bibliography ?? []),
        refDiagnosticsExtension(),
        refNavigationExtension({
          getLabels: () => projectIndex(this.project)?.data?.labels ?? [],
          getTexFiles: () => projectIndex(this.project)?.files.tex ?? [],
          onNavigate: (file, line) => {
            void openSource(file, line);
          },
        }),
      ]),
    }).state;
  }

  /** Tracks document edits without making cursor movement trigger index work. */
  get indexText(): Text {
    void this.docVersion;
    return this.state.doc;
  }

  update(state: EditorState): void {
    const changed = state.doc !== this.state.doc;
    this.state = state;
    if (!changed) return;
    this.docVersion++;
    editor.contentChanges++;
    this.dirty = !this.saved?.eq(state.doc);
    this.scheduleSave();
    this.scheduleFolds();
    if (!this.dirty) void this.run(() => this.clearJournal());
  }

  scheduleSave(): void {
    clearTimeout(this.saveTimer);
    if (editorSettings.autosave && this.dirty && this.conflict === undefined && !this.locked) {
      this.saveTimer = setTimeout(() => void this.save(), 2000);
    }
  }

  private scheduleFolds(delay = 200): void {
    if (!isLatex(this.path)) return;
    clearTimeout(this.foldTimer);
    const doc = this.state.doc;
    this.foldTimer = setTimeout(async () => {
      try {
        const lines = await latexFolds(doc.toString());
        if (this.disposed || doc !== this.state.doc) return;
        if (this.publishFolds) this.publishFolds(lines);
        else this.state = this.state.update({ effects: setFoldLines.of(lines) }).state;
      } catch (error) {
        if (!this.disposed) showError(error);
      }
    }, delay);
  }

  private run(operation: () => Promise<void>): Promise<boolean> {
    const result = this.queue.then(async () => {
      if (this.disposed) return false;
      try {
        await operation();
        return true;
      } catch (error) {
        showError(error);
        return false;
      }
    });
    this.queue = result.then(() => undefined);
    return result;
  }

  private async writeJournal(): Promise<void> {
    if (!this.dirty || this.journalled === this.state.doc) return;
    const doc = this.state.doc;
    await journalWrite(this.project, this.path, doc.toString(), this.revision);
    this.journalled = doc;
  }

  private async clearJournal(): Promise<void> {
    if (this.dirty || !this.journalled) return;
    await discardJournal(this.project, this.path);
    this.journalled = null;
  }

  save(): Promise<boolean> {
    return this.run(async () => {
      if (projectWrite || !this.dirty || this.conflict !== undefined) return;
      await this.write();
    });
  }

  private async write(): Promise<void> {
    if (this.revision === null) return;
    const doc = this.state.doc;
    try {
      this.revision = await writeFile(this.project, this.path, doc.toString(), this.revision);
    } catch (error) {
      if (
        code(error) === "conflict" ||
        code(error) === "not_found" ||
        code(error) === "read_only"
      ) {
        this.conflict = await readDisk(this.project, this.path);
        return;
      }
      throw error;
    }
    this.saved = doc;
    this.dirty = !this.state.doc.eq(doc);
    this.journalled = null;
    this.conflict = undefined;
    if (!editorSettings.autosave) editor.contentChanges++;
    if (this.dirty) await this.writeJournal();
  }

  private load(disk: FileContent): void {
    if (disk.read_only === this.readOnly) {
      this.state = this.state.update({
        changes: { from: 0, to: this.state.doc.length, insert: disk.text },
        selection: { anchor: Math.min(this.state.selection.main.head, disk.text.length) },
        annotations: Transaction.addToHistory.of(false),
      }).state;
    } else {
      this.readOnly = disk.read_only;
      this.state = this.createState(disk.text);
    }
    this.saved = this.state.doc;
    this.docVersion++;
    this.revision = disk.revision;
    this.dirty = false;
    this.conflict = undefined;
    this.publishReload?.();
    this.scheduleFolds(0);
  }

  changed(checkText = false): Promise<boolean> {
    return this.run(async () => {
      const disk = await readDisk(this.project, this.path);
      if (
        disk &&
        disk.revision === this.revision &&
        this.conflict === undefined &&
        (!checkText || disk.text === this.saved?.toString())
      )
        return;
      if (this.dirty || !disk) this.conflict = disk;
      else this.load(disk);
    });
  }

  settled(): Promise<void> {
    return this.queue;
  }

  private async resolve(operation: () => Promise<void>): Promise<void> {
    if (this.locked || this.conflict === undefined) return;
    this.locked = true;
    try {
      await this.run(operation);
    } finally {
      this.locked = false;
      this.scheduleSave();
    }
  }

  reload(): Promise<void> {
    return this.resolve(async () => {
      const disk = await readDisk(this.project, this.path);
      await discardJournal(this.project, this.path);
      this.journalled = null;
      if (disk) this.load(disk);
      else removeBuffer(this);
    });
  }

  keepMine(): Promise<void> {
    return this.resolve(async () => {
      const disk = this.conflict;
      if (disk === undefined || disk?.read_only || this.readOnly) return;
      if (disk === null) {
        try {
          await createFile(this.project, this.path);
        } catch (error) {
          if (code(error) !== "already_exists") throw error;
          this.conflict = await readDisk(this.project, this.path);
          return;
        }
        const created = await readFile(this.project, this.path);
        if (created.text || created.read_only) {
          this.conflict = created;
          return;
        }
        this.revision = created.revision;
      } else {
        this.revision = disk.revision;
      }
      await this.write();
    });
  }

  restore(entry: JournalEntry): void {
    const disk = this.state.doc;
    this.update(
      this.state.update({
        changes: { from: 0, to: disk.length, insert: entry.text },
      }).state,
    );
    this.journalled = this.state.doc;
  }

  markRecoveryConflict(disk: FileContent | null, baseRevision: string | null): void {
    if (!disk || (this.dirty && (disk.revision !== baseRevision || disk.read_only))) {
      this.dirty = true;
      this.revision = baseRevision;
      this.conflict = disk;
      this.scheduleSave();
    }
  }

  async preserve(): Promise<boolean> {
    return this.run(() => (this.dirty ? this.writeJournal() : this.clearJournal()));
  }

  dispose(): void {
    this.disposed = true;
    clearTimeout(this.saveTimer);
    clearTimeout(this.foldTimer);
    clearInterval(this.journalTimer);
  }
}

async function readDisk(id: string, path: RelPath): Promise<FileContent | null> {
  try {
    return await readFile(id, path);
  } catch (error) {
    if (code(error) === "not_found" || code(error) === "invalid_path") return null;
    throw error;
  }
}

export const buffers = new SvelteMap<RelPath, Buffer>();
export const editor = $state<{
  active: RelPath | null;
  recovery: JournalEntry[];
  contentChanges: number;
}>({
  active: null,
  recovery: [],
  contentChanges: 0,
});
let project: string | null = null;
let generation = 0;
let ready: Promise<void> = Promise.resolve();
let selection = 0;
let closing: Promise<boolean> | undefined;
let projectWrite: Promise<void> | undefined;

export async function editProjectFiles(
  id: string,
  operation: (protectedFiles: RelPath[]) => Promise<RelPath[]>,
): Promise<RelPath[]> {
  if (
    project !== id ||
    closing ||
    projectWrite ||
    [...buffers.values()].some((buffer) => buffer.locked)
  ) {
    throw { message_key: "editor.pendingOperation" };
  }
  const open = [...buffers.values()];
  for (const buffer of open) buffer.locked = true;
  const edit = (async () => {
    let files: RelPath[] = [];
    try {
      await Promise.all([ready, ...open.map((buffer) => buffer.settled())]);
      const protectedFiles = [
        ...open
          .filter((buffer) => buffer.dirty || buffer.conflict !== undefined)
          .map(({ path }) => path),
        ...editor.recovery.map(({ rel }) => rel),
      ];
      files = await operation(protectedFiles);
      if (files.length) editor.contentChanges++;
      return files;
    } finally {
      await Promise.all(
        open.filter((buffer) => !buffer.dirty).map((buffer) => buffer.changed(true)),
      );
      for (const buffer of open) {
        buffer.locked = false;
        if (!buffer.dirty && buffer.conflict === null && files.includes(buffer.path)) {
          removeBuffer(buffer);
        } else {
          buffer.scheduleSave();
        }
      }
      projectWrite = undefined;
    }
  })();
  projectWrite = edit.then(
    () => undefined,
    () => undefined,
  );
  return edit;
}

export function startEditor(id: string): void {
  for (const buffer of buffers.values()) buffer.dispose();
  buffers.clear();
  editor.active = null;
  editor.recovery = [];
  project = id;
  const mine = ++generation;
  ready = recoverJournal(id)
    .then((entries) => {
      if (mine === generation) editor.recovery = entries;
    })
    .catch(showError);
}

export function openBuffer(entry: TreeEntry): Promise<boolean> {
  if (entry.is_dir || entry.kind === "image" || entry.kind === "pdf") {
    return Promise.resolve(false);
  }
  return openSource(entry.path);
}

/** Opens a source file and optionally jumps to a one-based diagnostic line. */
export async function openSource(path: RelPath, line: number | null = null): Promise<boolean> {
  if (closing || projectWrite || !project) return false;
  const id = project;
  const mine = generation;
  const intent = ++selection;
  await ready;
  if (
    closing ||
    projectWrite ||
    mine !== generation ||
    editor.recovery.some(({ rel }) => rel === path)
  )
    return false;
  try {
    let buffer = buffers.get(path);
    if (!buffer) {
      const disk = await readFile(id, path);
      if (closing || projectWrite || mine !== generation) return false;
      buffer = buffers.get(path);
      if (!buffer) {
        buffer = new Buffer(id, path, disk);
        buffers.set(path, buffer);
      }
    }
    if (intent !== selection) return false;
    editor.active = path;
    buffer.jumpLine = line;
    return true;
  } catch (error) {
    showError(error);
    return false;
  }
}

export function selectBuffer(buffer: Buffer): void {
  selection++;
  editor.active = buffer.path;
}

function removeBuffer(buffer: Buffer): void {
  buffer.dispose();
  const paths = [...buffers.keys()];
  const index = paths.indexOf(buffer.path);
  buffers.delete(buffer.path);
  if (editor.active === buffer.path) editor.active = paths[index + 1] ?? paths[index - 1] ?? null;
}

/** Writes every modified file. False when some stayed modified (a conflict, a failed write). */
export async function saveAll(): Promise<boolean> {
  if (projectWrite) await projectWrite;
  await Promise.all([...buffers.values()].map((buffer) => buffer.save()));
  return [...buffers.values()].every((buffer) => !buffer.dirty);
}

export async function closeBuffer(buffer: Buffer): Promise<void> {
  if (buffer.locked || buffers.get(buffer.path) !== buffer) return;
  if (buffer.dirty) {
    const confirmed = await confirmAction(
      t("editor.close"),
      t("editor.saveBeforeClose", {
        name: buffer.name,
      }),
      t("editor.save"),
    );
    if (!confirmed || buffer.locked || buffers.get(buffer.path) !== buffer) return;
    await buffer.save();
    if (buffer.locked || buffers.get(buffer.path) !== buffer) return;
    if (buffer.dirty) {
      selectBuffer(buffer);
      return;
    }
  }
  removeBuffer(buffer);
}

export function closeForFileOperation(path: RelPath): boolean {
  const within = (rel: RelPath) => rel === path || rel.startsWith(path + "/");
  const affected = [...buffers.values()].filter((buffer) => within(buffer.path));
  if (
    projectWrite ||
    affected.some((buffer) => buffer.dirty || buffer.locked) ||
    editor.recovery.some((entry) => within(entry.rel))
  ) {
    showError({ message_key: "editor.pendingOperation" });
    return false;
  }
  for (const buffer of affected) removeBuffer(buffer);
  return true;
}

/** Flushes dirty buffers to the journal before the project or window closes. */
export function stopEditor(): Promise<boolean> {
  if (projectWrite) return projectWrite.then(stopEditor);
  if (closing) return closing;
  const open = [...buffers.values()];
  for (const buffer of open) buffer.locked = true;
  closing = Promise.all(open.map((buffer) => buffer.preserve()))
    .then((results) => {
      if (!results.every(Boolean)) {
        for (const buffer of open) {
          buffer.locked = false;
          buffer.scheduleSave();
        }
        return false;
      }
      cancelDialog();
      ++generation;
      for (const buffer of buffers.values()) buffer.dispose();
      buffers.clear();
      editor.active = null;
      editor.recovery = [];
      project = null;
      return true;
    })
    .finally(() => (closing = undefined));
  return closing;
}

export function filesChanged(event: FsChanged): void {
  if (event.project !== project) return;
  // Only an exact open file path can match. Windows also reports its parent folder.
  for (const { rel } of event.changes) void buffers.get(rel)?.changed();
}

export async function recoverBuffer(entry: JournalEntry, restore: boolean): Promise<void> {
  if (!project || closing || projectWrite) return;
  const id = project;
  const mine = generation;
  try {
    if (restore) {
      const disk = await readDisk(id, entry.rel);
      if (mine !== generation || closing) return;
      const alreadySaved = disk?.text === entry.text;
      if (alreadySaved) {
        await discardJournal(id, entry.rel);
        if (mine !== generation || closing) return;
      }
      const buffer = new Buffer(id, entry.rel, disk);
      if (!alreadySaved) {
        buffer.restore(entry);
        buffer.markRecoveryConflict(disk, entry.base_revision);
      }
      buffers.set(entry.rel, buffer);
      selectBuffer(buffer);
    } else {
      await discardJournal(id, entry.rel);
    }
    if (mine === generation)
      editor.recovery = editor.recovery.filter(({ rel }) => rel !== entry.rel);
  } catch (error) {
    showError(error);
  }
}
