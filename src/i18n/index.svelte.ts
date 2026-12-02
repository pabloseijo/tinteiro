import en from "./en.json";
import es from "./es.json";
import gl from "./gl.json";

const catalogs = { en, es, gl };
export type Locale = keyof typeof catalogs;
export type Key = keyof typeof en;

/** Language names are written in their own language, so they are not in the catalogs. */
export const LANGUAGES: { id: Locale; name: string }[] = [
  { id: "gl", name: "Galego" },
  { id: "es", name: "Español" },
  { id: "en", name: "English" },
];

const STORAGE_KEY = "tinteiro.language";

/** The override wins; otherwise the first language of the system that has a catalog. */
export function pickLocale(preferred: readonly string[], override: string | null): Locale {
  if (override && Object.hasOwn(catalogs, override)) return override as Locale;
  for (const tag of preferred) {
    const base = tag.toLowerCase().split("-")[0] ?? "";
    if (Object.hasOwn(catalogs, base)) return base as Locale;
  }
  return "en";
}

export function format(template: string, params: Record<string, string | number> = {}): string {
  return template.replace(/\{(\w+)\}/g, (match, name: string) =>
    name in params ? String(params[name]) : match,
  );
}

function readOverride(): Locale | null {
  try {
    const stored = localStorage.getItem(STORAGE_KEY);
    if (stored && Object.hasOwn(catalogs, stored)) return stored as Locale;
  } catch {
    // Storage can be unavailable; the system language is the safe default.
  }
  return null;
}

const state = $state({ override: readOverride() });

export const language = {
  get override(): Locale | null {
    return state.override;
  },
  get current(): Locale {
    return pickLocale(navigator.languages, state.override);
  },
};

export function setLanguage(locale: Locale | null): void {
  state.override = locale;
  try {
    if (locale) localStorage.setItem(STORAGE_KEY, locale);
    else localStorage.removeItem(STORAGE_KEY);
  } catch {
    // The choice still applies until the window closes.
  }
}

export function t(key: Key, params?: Record<string, string | number>): string {
  return format(catalogs[language.current][key], params);
}

/** The message for an `AppError` coming from the backend, or a generic one. */
export function errorText(error: unknown): string {
  const key = (error as { message_key?: unknown } | null)?.message_key;
  return typeof key === "string" && Object.hasOwn(en, key) ? t(key as Key) : t("error.unknown");
}

export { catalogs };
