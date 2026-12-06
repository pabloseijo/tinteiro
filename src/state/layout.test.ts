import { describe, expect, it } from "vitest";
import { layout, loadLayout, setFontSize, setSidebar, setSplit, setZoom } from "./layout.svelte";

describe("layout", () => {
  it("starts a project with no saved layout from the defaults, not from the previous project", () => {
    setSidebar(400);
    setSplit(0.7);
    loadLayout("a project that was never opened");
    expect(layout.sidebar).toBe(260);
    expect(layout.split).toBe(0.5);
  });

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

  it("keeps the zoom between 50% and 400%, rounded to a whole percent", () => {
    setZoom(0.1);
    expect(layout.zoom).toBe(0.5);
    setZoom(9);
    expect(layout.zoom).toBe(4);
    setZoom(1.2345);
    expect(layout.zoom).toBe(1.23);
    setZoom("page");
    expect(layout.zoom).toBe("page");
  });

  it("clamps editor font size between 11 and 24 px", () => {
    setFontSize(6);
    expect(layout.fontSize).toBe(11);
    setFontSize(40);
    expect(layout.fontSize).toBe(24);
    setFontSize(16.4);
    expect(layout.fontSize).toBe(16);
  });
});
