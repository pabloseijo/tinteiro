import type { Zoom } from "../pdf/position";

const SIDEBAR = { min: 180, max: 480 };
const SPLIT = { min: 0.2, max: 0.8 };

/** Sidebar width in pixels, the share of the work area given to the editor, and the PDF view. */
const DEFAULT: { sidebar: number; split: number; zoom: Zoom; dim: boolean; wrap: boolean } = {
  sidebar: 260,
  split: 0.5,
  zoom: "width",
  dim: false,
  wrap: true,
};
export const layout = $state({ ...DEFAULT });

const clamp = (value: number, min: number, max: number) => Math.min(max, Math.max(min, value));

export function setSidebar(width: number): void {
  layout.sidebar = clamp(width, SIDEBAR.min, SIDEBAR.max);
}

export function setZoom(zoom: Zoom): void {
  layout.zoom = typeof zoom === "number" ? clamp(Math.round(zoom * 100) / 100, 0.5, 4) : zoom;
}

export function setSplit(ratio: number): void {
  layout.split = clamp(ratio, SPLIT.min, SPLIT.max);
}

const keyFor = (project: string) => `tinteiro.layout.${project}`;

export function loadLayout(project: string): void {
  // A project with nothing saved starts from the defaults, not from the one just closed.
  layout.sidebar = DEFAULT.sidebar;
  layout.split = DEFAULT.split;
  layout.zoom = DEFAULT.zoom;
  layout.dim = DEFAULT.dim;
  layout.wrap = DEFAULT.wrap;
  try {
    const stored = JSON.parse(localStorage.getItem(keyFor(project)) ?? "{}") as Partial<
      typeof layout
    >;
    if (typeof stored.sidebar === "number") setSidebar(stored.sidebar);
    if (typeof stored.split === "number") setSplit(stored.split);
    if (typeof stored.zoom === "number" || stored.zoom === "width" || stored.zoom === "page") {
      setZoom(stored.zoom);
    }
    if (typeof stored.dim === "boolean") layout.dim = stored.dim;
    if (typeof stored.wrap === "boolean") layout.wrap = stored.wrap;
  } catch {
    // A missing or damaged entry leaves the current layout as it is.
  }
}

export function saveLayout(project: string): void {
  try {
    localStorage.setItem(keyFor(project), JSON.stringify({ ...layout }));
  } catch {
    // The layout then lasts only until the window closes.
  }
}
