import { describe, expect, it } from "vitest";
import { capture, PAGE_GAP, PAGE_PAD, restore, scaleFor, stack, visible } from "./position";

const heights = [800, 800, 400];
const tops = stack(heights);
const [, second = 0] = tops;

describe("pdf position", () => {
  it("stacks pages with a gap and a margin at the top", () => {
    expect(tops).toEqual([PAGE_PAD, PAGE_PAD + 800 + PAGE_GAP, PAGE_PAD + 1600 + 2 * PAGE_GAP]);
  });

  it("returns to the same page and share of the page after the pages change size", () => {
    const at = capture(tops, heights, second + 200);
    expect(at).toEqual({ page: 1, offset: 0.25 });
    const bigger = [1200, 1200, 600];
    expect(restore(stack(bigger), bigger, at)).toBe((stack(bigger)[1] ?? 0) + 300);
  });

  it("clamps a position past the last page of a shorter document", () => {
    const shorter = [800];
    expect(restore(stack(shorter), shorter, { page: 11, offset: 0.5 })).toBe(PAGE_PAD + 400);
  });

  it("fits the width, or the whole page, inside the margins", () => {
    const page = { width: 600, height: 800 };
    const box = { width: 648, height: 2000 };
    expect(scaleFor("width", page, box)).toBe(1);
    expect(scaleFor("page", page, { width: 648, height: 848 })).toBe(1);
    expect(scaleFor("page", page, { width: 2000, height: 448 })).toBe(0.5);
    expect(scaleFor(1.5, page, box)).toBe(1.5);
  });

  it("renders the visible pages and one more on each side", () => {
    expect(visible(tops, heights, 0, 100)).toEqual([0, 1]);
    expect(visible(tops, heights, second + 10, second + 100)).toEqual([0, 2]);
    expect(visible([], [], 0, 100)).toBeNull();
  });
});
