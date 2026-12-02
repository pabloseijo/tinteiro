import { describe, expect, it } from "vitest";
import { layout, setSidebar, setSplit } from "./layout.svelte";

describe("layout", () => {
  it("keeps the sidebar between 180 and 480 pixels", () => {
    setSidebar(10);
    expect(layout.sidebar).toBe(180);
    setSidebar(9000);
    expect(layout.sidebar).toBe(480);
    setSidebar(300);
    expect(layout.sidebar).toBe(300);
  });

  it("keeps the editor between 20% and 80% of the work area", () => {
    setSplit(0);
    expect(layout.split).toBe(0.2);
    setSplit(1);
    expect(layout.split).toBe(0.8);
  });
});
