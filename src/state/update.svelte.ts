import { t } from "../i18n/index.svelte";
import { checkForUpdates, installUpdate as install } from "../ipc/app";
import type { UpdateCheck } from "../ipc/bindings/UpdateCheck";
import { stopCompile } from "./compile.svelte";
import { saveAll } from "./editor.svelte";
import { showNotice } from "./feedback.svelte";

const startupKey = "tinteiro.checkUpdates";

/** `latest` is set only while a newer release is waiting to be installed. */
export const update = $state({ latest: null as string | null, installing: false });

export function checksAtStartup(): boolean {
  return localStorage.getItem(startupKey) !== "off";
}

export function setChecksAtStartup(on: boolean): void {
  localStorage.setItem(startupKey, on ? "on" : "off");
}

export async function checkUpdate(): Promise<UpdateCheck> {
  const result = await checkForUpdates();
  update.latest = result.update_available ? result.latest : null;
  return result;
}

/** Installing closes the app, so every open file is written first. */
export async function installUpdate(): Promise<void> {
  if (update.installing) return;
  update.installing = true;
  try {
    if (!(await saveAll())) return showNotice(t("update.saveFirst"));
    await stopCompile();
    await install();
  } catch {
    showNotice(t("update.failed"));
  } finally {
    update.installing = false;
  }
}
