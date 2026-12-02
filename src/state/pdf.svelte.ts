import type { PDFDocumentLoadingTask, PDFDocumentProxy, PDFPageProxy } from "pdfjs-dist";
import workerUrl from "pdfjs-dist/build/pdf.worker.min.mjs?url";
import { readOutputPdf } from "../ipc/compile";
import { showError } from "./feedback.svelte";

type Preview = {
  compile: number;
  started: number;
  doc: PDFDocumentProxy;
  pages: PDFPageProxy[];
};

export const pdf = $state<{ current: Preview | null }>({ current: null });

let latest = 0;
let loading: PDFDocumentLoadingTask | undefined;

function destroy(resource: { destroy(): Promise<void> } | undefined): void {
  if (resource) void resource.destroy().catch(console.error);
}

function cancelLoading(): void {
  const task = loading;
  loading = undefined;
  destroy(task);
}

/** Publishes a document only after its page geometry is ready. */
export async function loadPdf(project: string, compile: number): Promise<void> {
  const started = performance.now();
  const ticket = ++latest;
  cancelLoading();
  try {
    const bytes = await readOutputPdf(project, compile);
    if (ticket !== latest) return;
    const { getDocument, GlobalWorkerOptions } = await import("pdfjs-dist");
    if (ticket !== latest) return;
    GlobalWorkerOptions.workerSrc = workerUrl;
    const task = getDocument({ data: new Uint8Array(bytes) });
    loading = task;
    const doc = await task.promise;
    if (ticket !== latest) return;
    const pages = await Promise.all(
      Array.from({ length: doc.numPages }, (_, index) => doc.getPage(index + 1)),
    );
    if (ticket !== latest) return;
    loading = undefined;
    const old = pdf.current;
    pdf.current = { compile, started, doc, pages };
    destroy(old?.doc);
  } catch (error) {
    if (ticket !== latest) return;
    cancelLoading();
    showError(error);
  }
}

export function closePdf(): void {
  latest++;
  cancelLoading();
  const old = pdf.current;
  pdf.current = null;
  destroy(old?.doc);
}
