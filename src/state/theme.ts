export type ThemeSetting = "light" | "dark" | "system";
export type ResolvedTheme = "light" | "dark";

const STORAGE_KEY = "tinteiro.theme";
const DARK_QUERY = "(prefers-color-scheme: dark)";

/** Turns the user's setting into the theme to apply. "system" follows the operating system. */
export function resolveTheme(setting: ThemeSetting, systemPrefersDark: boolean): ResolvedTheme {
  if (setting === "system") return systemPrefersDark ? "dark" : "light";
  return setting;
}

export function readThemeSetting(): ThemeSetting {
  try {
    const stored = localStorage.getItem(STORAGE_KEY);
    if (stored === "light" || stored === "dark") return stored;
  } catch {
    // Storage can be unavailable; following the system is the safe default.
  }
  return "system";
}

export function applyTheme(setting: ThemeSetting): void {
  const systemPrefersDark = window.matchMedia(DARK_QUERY).matches;
  document.documentElement.dataset.theme = resolveTheme(setting, systemPrefersDark);
}

/** Keeps the window in step with the operating system while the setting is "system". */
export function followSystemTheme(): void {
  window.matchMedia(DARK_QUERY).addEventListener("change", () => applyTheme(readThemeSetting()));
}
