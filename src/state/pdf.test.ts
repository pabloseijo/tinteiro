import { getDocument, type PDFDocumentLoadingTask, type PDFDocumentProxy } from "pdfjs-dist";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { readOutputPdf } from "../ipc/compile";
import { showError } from "./feedback.svelte";
import { closePdf, loadPdf, pdf } from "./pdf.svelte";

vi.mock("pdfjs-dist", () => ({ getDocument: vi.fn(), GlobalWorkerOptions: {} }));
vi.mock("../ipc/compile", () => ({ readOutputPdf: vi.fn() }));
vi.mock("./feedback.svelte", () => ({ showError: vi.fn() }));

function task(promise: Promise<PDFDocumentProxy>) {
  const mock = { promise, destroy: vi.fn(async () => {}) };
  vi.mocked(getDocument).mockReturnValueOnce(mock as unknown as PDFDocumentLoadingTask);
  return mock;
}

beforeEach(() => {
  vi.resetAllMocks();
  vi.mocked(readOutputPdf).mockResolvedValue(new ArrayBuffer(8));
});

afterEach(closePdf);

describe("PDF loading", () => {
  it("destroys the worker when the PDF cannot be parsed", async () => {
    const error = new Error("invalid PDF");
    const invalid = task(Promise.reject(error));
    await loadPdf("project", 1);

    expect(readOutputPdf).toHaveBeenCalledWith("project", 1);
    expect(invalid.destroy).toHaveBeenCalledOnce();
    expect(showError).toHaveBeenCalledWith(error);
    expect(pdf.current).toBeNull();
  });

  it("keeps the previous preview when finding page sizes fails", async () => {
    const old = { numPages: 0, destroy: vi.fn(async () => {}) };
    task(Promise.resolve(old as unknown as PDFDocumentProxy));
    await loadPdf("project", 1);
    const error = new Error("getPage failed");
    const next = {
      numPages: 1,
      getPage: () => Promise.reject(error),
    };
    const invalid = task(Promise.resolve(next as unknown as PDFDocumentProxy));
    await loadPdf("project", 2);

    expect(pdf.current?.compile).toBe(1);
    expect(old.destroy).not.toHaveBeenCalled();
    expect(invalid.destroy).toHaveBeenCalledOnce();
    expect(showError).toHaveBeenCalledWith(error);
  });

  it("destroys an in-flight load on close and ignores its eventual rejection", async () => {
    let reject!: (error: Error) => void;
    const pending = task(new Promise((_resolve, fail) => (reject = fail)));
    const followed = loadPdf("project", 1);
    await vi.waitFor(() => expect(getDocument).toHaveBeenCalledOnce());
    closePdf();
    reject(new Error("worker destroyed"));
    await followed;

    expect(pending.destroy).toHaveBeenCalledOnce();
    expect(pdf.current).toBeNull();
    expect(showError).not.toHaveBeenCalled();
  });

  it("never creates a worker for bytes arriving after a newer request", async () => {
    let deliver!: (bytes: ArrayBuffer) => void;
    vi.mocked(readOutputPdf).mockReturnValueOnce(new Promise((resolve) => (deliver = resolve)));
    const old = loadPdf("project", 1);
    const doc = { numPages: 0, destroy: vi.fn(async () => {}) };
    task(Promise.resolve(doc as unknown as PDFDocumentProxy));
    await loadPdf("project", 2);
    deliver(new ArrayBuffer(8));
    await old;

    expect(getDocument).toHaveBeenCalledOnce();
    expect(pdf.current?.compile).toBe(2);
  });
});
