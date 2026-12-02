import { getDocument, GlobalWorkerOptions, type PDFDocumentProxy } from "pdfjs-dist";
import workerUrl from "pdfjs-dist/build/pdf.worker.min.mjs?url";
import { readOutputPdf } from "../ipc/compile";
import { showError } from "./feedback.svelte";

GlobalWorkerOptions.workerSrc = workerUrl;

// The document is a class instance, which `$state` leaves alone, so only the assignment is tracked.
export const pdf = $state<{ doc: PDFDocumentProxy | null }>({ doc: null });

let latest = 0;

/** Loads the PDF the last compilation built. A load that a newer one overtakes is dropped. */
export async function loadPdf(project: string): Promise<void> {
  const ticket = ++latest;
  try {
    const bytes = await readOutputPdf(project);
    const doc = await getDocument({ data: new Uint8Array(bytes) }).promise;
    if (ticket !== latest) return void doc.destroy();
    const old = pdf.doc;
    pdf.doc = doc;
    void old?.destroy();
  } catch (error) {
    if (ticket === latest) showError(error);
  }
}

export function closePdf(): void {
  latest++;
  void pdf.doc?.destroy();
  pdf.doc = null;
}
