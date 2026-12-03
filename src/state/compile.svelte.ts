import type { Diagnostic } from "../ipc/bindings/Diagnostic";
import type { CompileState } from "../ipc/bindings/CompileState";
import * as compileIpc from "../ipc/compile";
import { t } from "../i18n/index.svelte";
import { saveAll } from "./editor.svelte";
import { showError } from "./feedback.svelte";

export const build = $state<{
  state: CompileState | "idle";
  compile: number | null;
  elapsedMs: number | null;
  diagnostics: Diagnostic[];
  rawLog: string;
}>({ state: "idle", compile: null, elapsedMs: null, diagnostics: [], rawLog: "" });

let project: string | null = null;

/** Follows the compilations of one project; returns the function that stops following. */
export function startCompile(id: string): () => void {
  project = id;
  Object.assign(build, {
    state: "idle",
    compile: null,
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
  return () => {
    project = null;
    for (const stop of stops) void stop.then((unlisten) => unlisten());
  };
}

/** Saves every open file, then compiles, so the PDF matches what is on screen. */
export async function recompile(): Promise<void> {
  if (!project) return;
  try {
    if (!(await saveAll())) {
      showError(new Error(t("compile.unsaved")));
      return;
    }
    await compileIpc.compile(project, { engine_path: null });
  } catch (error) {
    showError(error);
  }
}

export async function stopCompile(): Promise<void> {
  if (!project) return;
  try {
    await compileIpc.cancelCompile(project);
  } catch (error) {
    showError(error);
  }
}

/** `Ctrl/Cmd+S` saves everything and compiles; `Ctrl/Cmd+Enter` compiles. */
export function compileShortcut(event: KeyboardEvent): void {
  if (!(event.ctrlKey || event.metaKey) || event.altKey || event.shiftKey) return;
  if (event.key.toLowerCase() !== "s" && event.key !== "Enter") return;
  event.preventDefault();
  void recompile();
}
