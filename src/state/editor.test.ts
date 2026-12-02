import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { readFile, writeFile } from "../ipc/files";
import { journalWrite } from "../ipc/journal";
import { Buffer, buffers, editorSettings, saveAll } from "./editor.svelte";

vi.hoisted(() => {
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
