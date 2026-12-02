/** Where the reader is: a page, and how far down it, as a share of the page height. */
export type Position = { page: number; offset: number };

export type Zoom = number | "width" | "page";

export const PAGE_GAP = 12;
export const PAGE_PAD = 24;

/** Tops and heights of pages stacked with `PAGE_GAP` between them. */
export function stack(heights: number[]): number[] {
  let top = PAGE_PAD;
  return heights.map((height) => {
    const at = top;
    top += height + PAGE_GAP;
    return at;
  });
}

export function capture(tops: number[], heights: number[], scrollTop: number): Position {
  let page = 0;
  while (page + 1 < tops.length && (tops[page + 1] ?? Infinity) <= scrollTop) page++;
  const height = heights[page] ?? 0;
  const offset = height ? (scrollTop - (tops[page] ?? 0)) / height : 0;
  return { page, offset: Math.min(1, Math.max(0, offset)) };
}

export function restore(tops: number[], heights: number[], at: Position): number {
  const page = Math.min(at.page, tops.length - 1);
  return Math.max(0, (tops[page] ?? 0) + at.offset * (heights[page] ?? 0));
}

/** Scale that makes a page of `page` points fill `box` pixels, or the number as it is. */
export function scaleFor(
  zoom: Zoom,
  page: { width: number; height: number },
  box: { width: number; height: number },
): number {
  if (typeof zoom === "number") return zoom;
  const byWidth = (box.width - 2 * PAGE_PAD) / page.width;
  if (zoom === "width") return byWidth;
  return Math.min(byWidth, (box.height - 2 * PAGE_PAD) / page.height);
}

/** The first and last pages that touch the viewport, widened by one page on each side. */
export function visible(
  tops: number[],
  heights: number[],
  from: number,
  to: number,
): [number, number] | null {
  const first = tops.findIndex((top, index) => top + (heights[index] ?? 0) >= from);
  const last = tops.filter((top) => top <= to).length - 1;
  if (first < 0 || last < first) return null;
  return [Math.max(0, first - 1), Math.min(tops.length - 1, last + 1)];
}
