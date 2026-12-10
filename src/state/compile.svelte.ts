import type { Diagnostic } from "../ipc/bindings/Diagnostic";
import type { CompileState } from "../ipc/bindings/CompileState";
import type { CompileEngine } from "../ipc/bindings/CompileEngine";
import * as compileIpc from "../ipc/compile";
import { t } from "../i18n/index.svelte";
import { buffers, editorSettings, saveAll } from "./editor.svelte";
import { confirmAction, showError } from "./feedback.svelte";

export const build = $state<{
  state: CompileState | "idle";
  compile: number | null;
  published: number | null;
  elapsedMs: number | null;
  diagnostics: Diagnostic[];
  rawLog: string;
}>({ state: "idle", compile: null, published: null, elapsedMs: null, diagnostics: [], rawLog: "" });

let project: string | null = null;
export const compileEngines: CompileEngine[] = [
  "tectonic",
  "fasttex",
  "pdflatex",
  "xelatex",
  "lualatex",
];
const defaultEngineKey = "tinteiro.defaultEngine";

export function readDefaultEngine(): CompileEngine {
  try {
    const stored = localStorage.getItem(defaultEngineKey) as CompileEngine | null;
    if (stored && compileEngines.includes(stored)) return stored;
  } catch {
    // Fallback to Tectonic if storage is unavailable.
  }
  return "tectonic";
}

export function setDefaultEngine(engine: CompileEngine): void {
  try {
    localStorage.setItem(defaultEngineKey, engine);
  } catch {
    // Still applies for the current session.
  }
}

const defaults = { engine: "tectonic" as CompileEngine, auto: false, draft: false, halt: true };
export const compileSettings = $state({ ...defaults });
const settingsKey = (id: string) => `tinteiro.compile.${id}`;
let autoTimer: ReturnType<typeof setTimeout> | undefined;
let listeners: Promise<unknown> = Promise.resolve();
let intent = 0;
let preparingManual = 0;

export function saveCompileSettings(id: string): void {
  const settings = { ...compileSettings };
  try {
    localStorage.setItem(settingsKey(id), JSON.stringify(settings));
  } catch {
    // The settings still apply in this window.
  }
  if (!settings.auto) clearTimeout(autoTimer);
}

function loadCompileSettings(id: string): void {
  Object.assign(compileSettings, { ...defaults, engine: readDefaultEngine() });
  try {
    const stored = JSON.parse(localStorage.getItem(settingsKey(id)) ?? "{}") as Partial<
      typeof defaults
    >;
    if (stored.engine && compileEngines.includes(stored.engine))
      compileSettings.engine = stored.engine;
    for (const key of ["auto", "draft", "halt"] as const) {
      if (typeof stored[key] === "boolean") compileSettings[key] = stored[key];
    }
  } catch {
    // Keep defaults if storage is unavailable or invalid.
  }
}

export function scheduleCompile(id: string): void {
  if (project !== id || !compileSettings.auto || preparingManual) return;
  clearTimeout(autoTimer);
  autoTimer = setTimeout(() => {
    if (project === id && compileSettings.auto) void recompile(false, true);
  }, 800);
}

const setupKey = "tinteiro.tectonic-setup-confirmed";
let setupConfirmed = false;
let setupOpen = false;

async function confirmFirstBuild(automatic: boolean): Promise<boolean> {
  if (setupConfirmed) return true;
  try {
    if (localStorage.getItem(setupKey) === "true") return true;
  } catch {
    // The setup choice can still be kept for this window.
  }
  if (automatic) return false;
  setupOpen = true;
  try {
    setupConfirmed = await confirmAction(
      t("compile.bundleTitle"),
      t("compile.bundleMessage"),
      t("compile.bundleContinue"),
    );
    if (setupConfirmed) {
      try {
        localStorage.setItem(setupKey, "true");
      } catch {
        // The confirmation still applies to this window.
      }
    }
    return setupConfirmed;
  } finally {
    setupOpen = false;
  }
}

/** Follows the compilations of one project; returns the function that stops following. */
export function startCompile(id: string): () => void {
  project = id;
  loadCompileSettings(id);
  Object.assign(build, {
    state: "idle",
    compile: null,
    published: null,
    elapsedMs: null,
    diagnostics: [],
    rawLog: "",
  });
  const stops = [
    compileIpc.onCompileState((event) => {
      if (event.project !== project) return;
      if (event.state === "running") {
        build.diagnostics = [];
        build.rawLog = "";
      }
      if (event.state === "succeeded") build.published = event.compile;
      Object.assign(build, { state: event.state, compile: event.compile });
      build.elapsedMs = event.state === "running" ? null : event.elapsed_ms;
    }),
    compileIpc.onCompileDiagnostics((event) => {
      if (event.project === project && event.compile === build.compile) {
        build.diagnostics.push(...event.items);
      }
    }),
    compileIpc.onCompileLog((event) => {
      if (event.project === project && event.compile === build.compile) build.rawLog += event.chunk;
    }),
  ];
  listeners = Promise.all(stops);
  return () => {
    intent++;
    clearTimeout(autoTimer);
    project = null;
    for (const stop of stops) void stop.then((unlisten) => unlisten());
  };
}

/** Saves every open file, then compiles, so the PDF matches what is on screen. */
export async function recompile(scratch = false, automatic = false): Promise<void> {
  const id = project;
  if (!id || setupOpen || (automatic && preparingManual)) return;
  if (automatic && !editorSettings.autosave && [...buffers.values()].some((buffer) => buffer.dirty))
    return;
  clearTimeout(autoTimer);
  const request = ++intent;
  if (!automatic) preparingManual = request;
  const { engine, draft, halt } = compileSettings;
  try {
    if (engine === "tectonic" && !(await confirmFirstBuild(automatic))) return;
    await listeners;
    if (project !== id || request !== intent) return;
    if (!(await saveAll())) {
      if (!automatic) showError({ message_key: "compile.unsaved" });
      return;
    }
    if (project === id && request === intent && (!automatic || compileSettings.auto)) {
      await compileIpc.compile(id, {
        engine_path: null,
        engine,
        draft,
        halt_on_error: halt,
        scratch,
      });
    }
  } catch (error) {
    if (project === id && request === intent) showError(error);
  } finally {
    if (preparingManual === request) preparingManual = 0;
  }
}

export async function stopCompile(): Promise<void> {
  intent++;
  clearTimeout(autoTimer);
  if (!project) return;
  try {
    await compileIpc.cancelCompile(project);
  } catch (error) {
    showError(error);
  }
}

/** Files Tectonic has fetched so far in this log; only the first compiles of a project download. */
export function downloadCount(log: string): number {
  return log.match(/^note: downloading /gm)?.length ?? 0;
}

/** `Ctrl/Cmd+S` saves everything and compiles; `Ctrl/Cmd+Enter` compiles. */
export function compileShortcut(event: KeyboardEvent): void {
  if (!(event.ctrlKey || event.metaKey) || event.altKey || event.shiftKey) return;
  if (event.key.toLowerCase() !== "s" && event.key !== "Enter") return;
  event.preventDefault();
  void recompile();
}
