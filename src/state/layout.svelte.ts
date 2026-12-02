const SIDEBAR = { min: 180, max: 480 };
const SPLIT = { min: 0.2, max: 0.8 };

/** Sidebar width in pixels, and the share of the work area given to the editor. */
const DEFAULT = { sidebar: 260, split: 0.5 };
export const layout = $state({ ...DEFAULT });

const clamp = (value: number, min: number, max: number) => Math.min(max, Math.max(min, value));

export function setSidebar(width: number): void {
  layout.sidebar = clamp(width, SIDEBAR.min, SIDEBAR.max);
}

export function setSplit(ratio: number): void {
  layout.split = clamp(ratio, SPLIT.min, SPLIT.max);
}

const keyFor = (project: string) => `tinteiro.layout.${project}`;

export function loadLayout(project: string): void {
  // A project with nothing saved starts from the defaults, not from the one just closed.
  layout.sidebar = DEFAULT.sidebar;
  layout.split = DEFAULT.split;
  try {
    const stored = JSON.parse(localStorage.getItem(keyFor(project)) ?? "{}") as Partial<
      typeof layout
    >;
    if (typeof stored.sidebar === "number") setSidebar(stored.sidebar);
    if (typeof stored.split === "number") setSplit(stored.split);
  } catch {
    // A missing or damaged entry leaves the current layout as it is.
  }
}

export function saveLayout(project: string): void {
  try {
    localStorage.setItem(
      keyFor(project),
      JSON.stringify({ sidebar: layout.sidebar, split: layout.split }),
    );
  } catch {
    // The layout then lasts only until the window closes.
  }
}
