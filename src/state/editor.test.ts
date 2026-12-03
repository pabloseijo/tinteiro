import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { readFile, writeFile } from "../ipc/files";
import { discardJournal, journalWrite, recoverJournal } from "../ipc/journal";
import type { JournalEntry } from "../ipc/bindings/JournalEntry";
import {
  Buffer,
  buffers,
  closeBuffer,
  editor,
  editorSettings,
  recoverBuffer,
  saveAll,
  startEditor,
  stopEditor,
} from "./editor.svelte";
import { dialog } from "./feedback.svelte";

vi.hoisted(() => {
  vi.stubGlobal("navigator", { languages: ["en"] });
  vi.stubGlobal("localStorage", { getItem: () => null, setItem: () => undefined });
});
vi.mock("../ipc/files", () => ({ readFile: vi.fn(), writeFile: vi.fn(), createFile: vi.fn() }));
vi.mock("../ipc/journal", () => ({
  journalWrite: vi.fn(),
  discardJournal: vi.fn(),
  recoverJournal: vi.fn(),
}));
vi.mock("../ipc/editor", () => ({ latexFolds: vi.fn(async () => []) }));

const original = { text: "first", revision: "a", read_only: false };
const external = { text: "other editor", revision: "b", read_only: false };
let buffer: Buffer;

function type(insert: string) {
  buffer.update(buffer.state.update({ changes: { from: buffer.state.doc.length, insert } }).state);
}

beforeEach(() => {
  vi.useFakeTimers();
  vi.resetAllMocks();
  editorSettings.autosave = true;
  buffer = new Buffer("project", "sub/file.txt", original);
});

afterEach(() => {
  buffer.dispose();
  vi.useRealTimers();
});

describe("editor persistence", () => {
  it("journals dirty text before the two-second autosave", async () => {
    vi.mocked(writeFile).mockResolvedValue("saved");
    type(" edit");
    await vi.advanceTimersByTimeAsync(1000);
    expect(journalWrite).toHaveBeenCalledWith("project", "sub/file.txt", "first edit", "a");
    expect(writeFile).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(1000);
    expect(writeFile).toHaveBeenCalledWith("project", "sub/file.txt", "first edit", "a");
    expect(buffer.dirty).toBe(false);
  });

  it("retains edits made while an earlier save is in flight", async () => {
    let finish!: (revision: string) => void;
    const first = new Promise<string>((resolve) => (finish = resolve));
    vi.mocked(writeFile).mockReturnValueOnce(first).mockResolvedValueOnce("next");
    type(" edit");
    const save = buffer.save();
    await vi.advanceTimersByTimeAsync(0);
    type(" more");
    finish("saved");
    await save;
    expect(buffer.dirty).toBe(true);
    expect(journalWrite).toHaveBeenLastCalledWith(
      "project",
      "sub/file.txt",
      "first edit more",
      "saved",
    );
    await vi.advanceTimersByTimeAsync(2000);
    expect(writeFile).toHaveBeenLastCalledWith(
      "project",
      "sub/file.txt",
      "first edit more",
      "saved",
    );
    expect(buffer.dirty).toBe(false);
  });

  it("requires an explicit decision before saving over an external revision", async () => {
    vi.mocked(readFile).mockResolvedValue(external);
    vi.mocked(writeFile).mockResolvedValue("saved");
    type(" edit");
    await buffer.changed();
    await vi.advanceTimersByTimeAsync(3000);
    expect(buffer.conflict).toEqual(external);
    expect(writeFile).not.toHaveBeenCalled();
    await buffer.keepMine();
    expect(writeFile).toHaveBeenCalledWith("project", "sub/file.txt", "first edit", "b");
    expect(buffer.dirty).toBe(false);
  });

  it("does not report everything saved while a buffer is in conflict", async () => {
    vi.mocked(readFile).mockResolvedValue(external);
    vi.mocked(writeFile).mockResolvedValue("saved");
    buffers.set("sub/file.txt", buffer);
    type(" edit");
    await buffer.changed();
    await vi.advanceTimersByTimeAsync(3000);
    expect(await saveAll()).toBe(false);
    buffers.clear();
  });
});

describe("project editor", () => {
  const recovered: JournalEntry = {
    rel: "sub/file.txt",
    text: original.text,
    base_revision: original.revision,
    saved_at: 1,
  };

  beforeEach(() => {
    vi.mocked(recoverJournal).mockResolvedValue([recovered]);
    startEditor("project");
  });

  afterEach(async () => {
    await stopEditor();
    dialog.ask = null;
  });

  it("discards a journal entry when its text is already on disk", async () => {
    vi.mocked(readFile).mockResolvedValue(original);
    await recoverBuffer(recovered, true);

    expect(discardJournal).toHaveBeenCalledWith("project", recovered.rel);
    expect(buffers.get(recovered.rel)?.dirty).toBe(false);
    expect(editor.recovery).toEqual([]);
  });

  it("keeps the journal when a deleted file had unsaved empty text", async () => {
    vi.mocked(readFile).mockRejectedValue({ code: "not_found" });
    await recoverBuffer({ ...recovered, text: "" }, true);

    expect(buffers.get(recovered.rel)?.dirty).toBe(true);
    expect(buffers.get(recovered.rel)?.conflict).toBeNull();
    expect(discardJournal).not.toHaveBeenCalled();
  });

  it("cancels the save dialog when the project closes", async () => {
    type(" edit");
    buffers.set(buffer.path, buffer);
    editor.active = buffer.path;
    const pending = closeBuffer(buffer);
    const ask = dialog.ask;
    if (ask?.kind !== "confirm") throw new Error("Expected a save confirmation");

    await stopEditor();
    expect(dialog.ask).toBeNull();
    ask.resolve(true);
    await pending;

    expect(editor.active).toBeNull();
    expect(writeFile).not.toHaveBeenCalled();
    expect(journalWrite).toHaveBeenCalledWith("project", buffer.path, "first edit", "a");
  });

  it("ignores a save confirmation for a tab that has since been replaced", async () => {
    type(" edit");
    buffers.set(buffer.path, buffer);
    const pending = closeBuffer(buffer);
    const replacement = new Buffer("project", buffer.path, original);
    buffers.set(buffer.path, replacement);
    buffer.dispose();
    const ask = dialog.ask;
    if (ask?.kind !== "confirm") throw new Error("Expected a save confirmation");
    ask.resolve(true);
    await pending;

    expect(editor.active).toBeNull();
    expect(buffers.get(buffer.path)).toBe(replacement);
    expect(writeFile).not.toHaveBeenCalled();
  });
});
