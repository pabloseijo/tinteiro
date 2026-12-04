import { describe, expect, it, vi } from "vitest";
import {
  CommandRegistry,
  formatShortcut,
  normalizeShortcut,
  shortcutFromEvent,
  type StorageLike,
} from "./registry";

function memoryStorage(): StorageLike {
  const map = new Map<string, string>();
  return {
    getItem: (key) => map.get(key) ?? null,
    setItem: (key, value) => void map.set(key, value),
    removeItem: (key) => void map.delete(key),
  };
}

describe("command registry", () => {
  it("normalizes and formats shortcuts across platforms", () => {
    expect(normalizeShortcut("ctrl+shift+p")).toBe("Mod+Shift+P");
    expect(normalizeShortcut("Cmd+Alt+j")).toBe("Mod+Alt+J");
    expect(normalizeShortcut("p")).toBeNull();
    expect(normalizeShortcut("F5")).toBe("F5");
    expect(formatShortcut("Mod+Shift+P", false)).toBe("Ctrl+Shift+P");
    expect(formatShortcut("Mod+Shift+P", true)).toBe("⌘⇧P");
  });

  it("extracts shortcuts from keyboard events and ignores bare modifiers", () => {
    expect(
      shortcutFromEvent({
        key: "Control",
        code: "ControlLeft",
        ctrlKey: true,
        metaKey: false,
        altKey: false,
        shiftKey: false,
      }),
    ).toBeNull();
    expect(
      shortcutFromEvent({
        key: "P",
        code: "KeyP",
        ctrlKey: true,
        metaKey: false,
        altKey: false,
        shiftKey: true,
      }),
    ).toBe("Mod+Shift+P");
  });

  it("rebinds shortcuts, detects conflicts, persists overrides, and resets", () => {
    const storage = memoryStorage();
    const reg = new CommandRegistry(storage);
    const runA = vi.fn();
    const runB = vi.fn();
    reg.register({
      id: "compile.run",
      titleKey: "compile.run",
      defaultKeys: "Mod+S",
      run: runA,
    });
    reg.register({
      id: "sidebar.search",
      titleKey: "projectSearch.title",
      defaultKeys: "Mod+Shift+F",
      run: runB,
    });

    // Collision with an existing command is rejected.
    const conflict = reg.rebind("compile.run", "Mod+Shift+F");
    expect(conflict.ok).toBe(false);
    if (!conflict.ok) expect(conflict.conflict?.id).toBe("sidebar.search");

    // Non-colliding rebind succeeds and triggers on the new shortcut.
    expect(reg.rebind("compile.run", "Mod+B")).toEqual({ ok: true });
    expect(reg.keysFor("compile.run")).toBe("Mod+B");
    expect(
      reg.handleKeydown({
        key: "s",
        code: "KeyS",
        ctrlKey: true,
        metaKey: false,
        altKey: false,
        shiftKey: false,
      }),
    ).toBe(false);
    expect(runA).not.toHaveBeenCalled();

    const preventDefault = vi.fn();
    expect(
      reg.handleKeydown({
        key: "b",
        code: "KeyB",
        ctrlKey: true,
        metaKey: false,
        altKey: false,
        shiftKey: false,
        preventDefault,
      }),
    ).toBe(true);
    expect(preventDefault).toHaveBeenCalledTimes(1);
    expect(runA).toHaveBeenCalledTimes(1);

    // A fresh registry instance loads the persisted override.
    const reloaded = new CommandRegistry(storage);
    reloaded.register({
      id: "compile.run",
      titleKey: "compile.run",
      defaultKeys: "Mod+S",
      run: runA,
    });
    expect(reloaded.keysFor("compile.run")).toBe("Mod+B");

    // Reset restores the default shortcut.
    expect(reloaded.reset("compile.run")).toEqual({ ok: true });
    expect(reloaded.keysFor("compile.run")).toBe("Mod+S");
  });

  it("respects the `when` predicate when executing shortcuts", () => {
    const reg = new CommandRegistry(memoryStorage());
    let enabled = false;
    const run = vi.fn();
    reg.register({
      id: "compile.stop",
      titleKey: "compile.stop",
      defaultKeys: "Mod+Shift+X",
      when: () => enabled,
      run,
    });

    const evt = {
      key: "X",
      code: "KeyX",
      ctrlKey: true,
      metaKey: false,
      altKey: false,
      shiftKey: true,
    };
    expect(reg.handleKeydown(evt)).toBe(false);
    enabled = true;
    expect(reg.handleKeydown(evt)).toBe(true);
    expect(run).toHaveBeenCalledTimes(1);
  });
});
