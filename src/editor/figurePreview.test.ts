import { describe, expect, it, vi } from "vitest";

vi.mock("pdfjs-dist/build/pdf.worker.min.mjs?url", () => ({ default: "" }));
vi.mock("../ipc/files", () => ({ readBinary: vi.fn() }));
vi.mock("../state/index.svelte", () => ({ projectIndex: vi.fn() }));

const { figureAt, resolveFigure } = await import("./figurePreview");

describe("figure preview", () => {
  const line = String.raw`See \includegraphics[width=4cm]{figs/plot} and \includegraphics{photo.jpg}.`;

  it("finds the figure under the pointer, options included", () => {
    expect(figureAt(line, line.indexOf("width"))).toBe("figs/plot");
    expect(figureAt(line, line.indexOf("photo"))).toBe("photo.jpg");
    expect(figureAt(line, line.indexOf("and"))).toBeNull();
  });

  it("tries the usual extensions from the project root", () => {
    const graphics = ["figs/plot.pdf", "figs/plot.png", "photo.jpg"];
    expect(resolveFigure("figs/plot", graphics)).toBe("figs/plot.pdf");
    expect(resolveFigure("./photo.jpg", graphics)).toBe("photo.jpg");
    expect(resolveFigure("missing", graphics)).toBeNull();
  });

  it("previews only formats the webview can draw", () => {
    const graphics = ["logo.SVG", "scan.tif", "old.eps"];
    expect(resolveFigure("logo.SVG", graphics)).toBe("logo.SVG");
    expect(resolveFigure("scan.tif", graphics)).toBeNull();
    expect(resolveFigure("old.eps", graphics)).toBeNull();
  });
});
