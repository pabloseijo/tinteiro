import type { Key } from "../i18n/index.svelte";

export interface Command {
  id: string;
  titleKey: Key;
  defaultKeys: string | null;
  when?: () => boolean;
  run: () => void | Promise<void>;
}

export interface KeyEventLike {
  key: string;
  code?: string;
  ctrlKey: boolean;
  metaKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
  preventDefault?: () => void;
}

export interface StorageLike {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

const STORAGE_KEY = "tinteiro.shortcuts";
const MODIFIER_KEYS = new Set(["Control", "Meta", "Alt", "Shift"]);

function canonicalMainKey(key: string, code?: string): string | null {
  if (code) {
    if (/^Key[A-Z]$/.test(code)) return code.slice(3);
    if (/^Digit[0-9]$/.test(code)) return code.slice(5);
    if (/^F([1-9]|1[0-2])$/.test(code)) return code;
    if (code === "Enter" || code === "Space" || code === "Tab" || code === "Backspace") {
      return code;
    }
  }
  if (MODIFIER_KEYS.has(key)) return null;
  if (key === " ") return "Space";
  if (/^[a-zA-Z0-9]$/.test(key)) return key.toUpperCase();
  if (/^F([1-9]|1[0-2])$/i.test(key)) return key.toUpperCase();
  if (key === "Enter" || key === "Tab" || key === "Backspace" || key === "Space") return key;
  return null;
}

/** Normalizes a shortcut string such as `ctrl+shift+p` into `Mod+Shift+P`. */
export function normalizeShortcut(raw: string): string | null {
  const parts = raw
    .split("+")
    .map((part) => part.trim())
    .filter(Boolean);
  if (!parts.length) return null;

  let mod = false;
  let alt = false;
  let shift = false;
  let main: string | null = null;

  for (const part of parts) {
    const lower = part.toLowerCase();
    if (
      lower === "mod" ||
      lower === "ctrl" ||
      lower === "control" ||
      lower === "cmd" ||
      lower === "meta"
    ) {
      mod = true;
    } else if (lower === "alt" || lower === "option") {
      alt = true;
    } else if (lower === "shift") {
      shift = true;
    } else {
      if (main !== null) return null;
      main = canonicalMainKey(part);
      if (!main) return null;
    }
  }

  if (!main) return null;
  const isFunctionKey = /^F([1-9]|1[0-2])$/.test(main);
  if (!mod && !alt && !isFunctionKey) return null;

  const out: string[] = [];
  if (mod) out.push("Mod");
  if (alt) out.push("Alt");
  if (shift) out.push("Shift");
  out.push(main);
  return out.join("+");
}

/** Extracts a canonical shortcut from a keyboard event, or null if not bindable. */
export function shortcutFromEvent(event: KeyEventLike): string | null {
  if (MODIFIER_KEYS.has(event.key)) return null;
  const main = canonicalMainKey(event.key, event.code);
  if (!main) return null;
  const mod = event.ctrlKey || event.metaKey;
  const isFunctionKey = /^F([1-9]|1[0-2])$/.test(main);
  if (!mod && !event.altKey && !isFunctionKey) return null;

  const out: string[] = [];
  if (mod) out.push("Mod");
  if (event.altKey) out.push("Alt");
  if (event.shiftKey) out.push("Shift");
  out.push(main);
  return out.join("+");
}

/** Formats a canonical shortcut for display in the UI. */
export function formatShortcut(shortcut: string | null, mac?: boolean): string {
  if (!shortcut) return "";
  const isMac =
    mac ?? (typeof navigator !== "undefined" && /Mac|iPhone|iPad/i.test(navigator.platform));
  const parts = shortcut.split("+");
  if (isMac) {
    return parts
      .map((part) => {
        if (part === "Mod") return "⌘";
        if (part === "Alt") return "⌥";
        if (part === "Shift") return "⇧";
        if (part === "Enter") return "↵";
        return part;
      })
      .join("");
  }
  return parts.map((part) => (part === "Mod" ? "Ctrl" : part)).join("+");
}

function defaultStorage(): StorageLike | null {
  try {
    return typeof localStorage === "undefined" ? null : localStorage;
  } catch {
    return null;
  }
}

export class CommandRegistry {
  private readonly commands = new Map<string, Command>();
  private readonly overrides = new Map<string, string | null>();
  private readonly listeners = new Set<() => void>();
  private readonly storage: StorageLike | null;

  constructor(storage: StorageLike | null = defaultStorage()) {
    this.storage = storage;
    this.loadOverrides();
  }

  subscribe(listener: () => void): () => void {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  }

  private notify(): void {
    for (const listener of this.listeners) listener();
  }

  private loadOverrides(): void {
    this.overrides.clear();
    if (!this.storage) return;
    try {
      const raw = this.storage.getItem(STORAGE_KEY);
      if (!raw) return;
      const parsed: unknown = JSON.parse(raw);
      if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) return;
      for (const [id, value] of Object.entries(parsed as Record<string, unknown>)) {
        if (value === null) {
          this.overrides.set(id, null);
        } else if (typeof value === "string") {
          const normalized = normalizeShortcut(value);
          if (normalized) this.overrides.set(id, normalized);
        }
      }
    } catch {
      // Ignore corrupt or unavailable storage.
    }
  }

  private persistOverrides(): void {
    if (!this.storage) return;
    try {
      if (this.overrides.size === 0) {
        this.storage.removeItem(STORAGE_KEY);
      } else {
        this.storage.setItem(STORAGE_KEY, JSON.stringify(Object.fromEntries(this.overrides)));
      }
    } catch {
      // Overrides still apply for the current window.
    }
  }

  register(command: Command): () => void {
    const normalizedDefault = command.defaultKeys ? normalizeShortcut(command.defaultKeys) : null;
    this.commands.set(command.id, { ...command, defaultKeys: normalizedDefault });
    this.notify();
    return () => {
      if (this.commands.get(command.id)?.run === command.run) {
        this.commands.delete(command.id);
        this.notify();
      }
    };
  }

  list(onlyAvailable = false): Command[] {
    const all = [...this.commands.values()];
    return onlyAvailable ? all.filter((cmd) => (cmd.when ? cmd.when() : true)) : all;
  }

  keysFor(id: string): string | null {
    if (this.overrides.has(id)) return this.overrides.get(id) ?? null;
    return this.commands.get(id)?.defaultKeys ?? null;
  }

  hasOverride(id: string): boolean {
    return this.overrides.has(id);
  }

  findConflict(id: string, keys: string): Command | null {
    const normalized = normalizeShortcut(keys);
    if (!normalized) return null;
    for (const command of this.commands.values()) {
      if (command.id === id) continue;
      if (this.keysFor(command.id) === normalized) return command;
    }
    return null;
  }

  rebind(id: string, keys: string | null): { ok: true } | { ok: false; conflict?: Command } {
    const command = this.commands.get(id);
    if (!command) return { ok: false };
    if (keys === null) {
      if (command.defaultKeys === null) this.overrides.delete(id);
      else this.overrides.set(id, null);
      this.persistOverrides();
      this.notify();
      return { ok: true };
    }
    const normalized = normalizeShortcut(keys);
    if (!normalized) return { ok: false };
    const conflict = this.findConflict(id, normalized);
    if (conflict) return { ok: false, conflict };
    if (normalized === command.defaultKeys) this.overrides.delete(id);
    else this.overrides.set(id, normalized);
    this.persistOverrides();
    this.notify();
    return { ok: true };
  }

  reset(id: string): { ok: true } | { ok: false; conflict: Command } {
    const command = this.commands.get(id);
    if (!command) return { ok: true };
    if (command.defaultKeys) {
      const conflict = this.findConflict(id, command.defaultKeys);
      if (conflict) return { ok: false, conflict };
    }
    this.overrides.delete(id);
    this.persistOverrides();
    this.notify();
    return { ok: true };
  }

  resetAll(): void {
    this.overrides.clear();
    this.persistOverrides();
    this.notify();
  }

  execute(id: string): boolean {
    const command = this.commands.get(id);
    if (!command) return false;
    if (command.when && !command.when()) return false;
    void command.run();
    return true;
  }

  handleKeydown(event: KeyEventLike): boolean {
    const pressed = shortcutFromEvent(event);
    if (!pressed) return false;
    for (const command of this.commands.values()) {
      if (this.keysFor(command.id) !== pressed) continue;
      if (command.when && !command.when()) continue;
      event.preventDefault?.();
      void command.run();
      return true;
    }
    return false;
  }
}

export const commands = new CommandRegistry();
