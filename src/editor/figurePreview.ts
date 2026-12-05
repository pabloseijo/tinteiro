import { hoverTooltip } from "@codemirror/view";
import workerUrl from "pdfjs-dist/build/pdf.worker.min.mjs?url";
import { readBinary } from "../ipc/files";
import { projectIndex } from "../state/index.svelte";

const command = /\\includegraphics\s*(?:\[[^\]]*\]\s*)?\{([^}]*)\}/g;
const extensions = ["", ".pdf", ".png", ".jpg", ".jpeg"];
// Formats the webview can draw; EPS and TIFF figures get no preview.
const types: Record<string, string> = {
  png: "image/png",
  jpg: "image/jpeg",
  jpeg: "image/jpeg",
  gif: "image/gif",
  webp: "image/webp",
  bmp: "image/bmp",
  svg: "image/svg+xml",
};
const extensionOf = (path: string) => path.slice(path.lastIndexOf(".") + 1).toLowerCase();
const WIDTH = 320;

/** The path written in the `\includegraphics` that covers `offset` in this line, if any. */
export function figureAt(line: string, offset: number): string | null {
  for (const match of line.matchAll(command)) {
    if (offset >= match.index && offset <= match.index + match[0].length) {
      return match[1]?.trim() || null;
    }
  }
  return null;
}

/** LaTeX looks for the figure from the project root and tries the usual extensions. */
export function resolveFigure(name: string, graphics: string[]): string | null {
  const path = name.replace(/^\.\//, "");
  const known = new Set(graphics);
  const found = extensions.map((ext) => path + ext).find((candidate) => known.has(candidate));
  const ext = found && extensionOf(found);
  return ext && (ext === "pdf" || ext in types) ? found : null;
}

async function render(
  project: string,
  path: string,
): Promise<{ dom: HTMLElement; cleanup?: () => void }> {
  const bytes = await readBinary(project, path);
  const ext = extensionOf(path);
  if (ext !== "pdf") {
    const image = document.createElement("img");
    const url = URL.createObjectURL(new Blob([bytes], { type: types[ext] }));
    let revoked = false;
    const revoke = () => {
      if (revoked) return;
      revoked = true;
      URL.revokeObjectURL(url);
    };
    image.onload = image.onerror = revoke;
    image.src = url;
    image.style.maxWidth = `${WIDTH}px`;
    image.style.maxHeight = `${WIDTH}px`;
    return { dom: image, cleanup: revoke };
  }
  const { getDocument, GlobalWorkerOptions } = await import("pdfjs-dist");
  GlobalWorkerOptions.workerSrc = workerUrl;
  const doc = await getDocument({ data: new Uint8Array(bytes) }).promise;
  try {
    const page = await doc.getPage(1);
    const viewport = page.getViewport({ scale: WIDTH / page.getViewport({ scale: 1 }).width });
    const canvas = document.createElement("canvas");
    canvas.width = Math.ceil(viewport.width);
    canvas.height = Math.ceil(viewport.height);
    await page.render({ canvas, viewport }).promise;
    return { dom: canvas };
  } finally {
    void doc.destroy();
  }
}

export function figurePreview(project: string) {
  return hoverTooltip(async (view, pos) => {
    const line = view.state.doc.lineAt(pos);
    const name = figureAt(line.text, pos - line.from);
    const graphics = projectIndex(project)?.files.graphics ?? [];
    const path = name && resolveFigure(name, graphics);
    if (!path) return null;
    const rendered = await render(project, path).catch(() => null);
    if (!rendered) return null;
    rendered.dom.classList.add("cm-figure-preview");
    return {
      pos,
      above: true,
      create: () => ({ dom: rendered.dom, destroy: rendered.cleanup }),
    };
  });
}
