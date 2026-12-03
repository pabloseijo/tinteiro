import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { CompileDiagnostics } from "./bindings/CompileDiagnostics";
import type { CompileLog } from "./bindings/CompileLog";
import type { CompileOptions } from "./bindings/CompileOptions";
import type { CompileStateChanged } from "./bindings/CompileStateChanged";

export function compile(id: string, options: CompileOptions): Promise<number> {
  return invoke("compile", { id, options });
}

export function cancelCompile(id: string): Promise<void> {
  return invoke("cancel_compile", { id });
}

export function onCompileState(handler: (event: CompileStateChanged) => void): Promise<UnlistenFn> {
  return listen<CompileStateChanged>("compile:state", (event) => handler(event.payload));
}

export function onCompileDiagnostics(
  handler: (event: CompileDiagnostics) => void,
): Promise<UnlistenFn> {
  return listen<CompileDiagnostics>("compile:diagnostics", (event) => handler(event.payload));
}

export function readOutputPdf(id: string, compile: number): Promise<ArrayBuffer> {
  return invoke<ArrayBuffer>("read_output_pdf", { id, compile });
}

export function onCompileLog(handler: (event: CompileLog) => void): Promise<UnlistenFn> {
  return listen<CompileLog>("compile:log", (event) => handler(event.payload));
}
