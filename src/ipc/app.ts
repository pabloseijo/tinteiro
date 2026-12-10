import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { AppInfo } from "./bindings/AppInfo";
import type { UpdateCheck } from "./bindings/UpdateCheck";

export function getAppInfo(): Promise<AppInfo> {
  return invoke<AppInfo>("app_info");
}

export function checkForUpdates(): Promise<UpdateCheck> {
  return invoke<UpdateCheck>("check_for_updates");
}

export function installUpdate(): Promise<void> {
  return invoke("install_update");
}

export function takePendingDeepLink(): Promise<string | null> {
  return invoke<string | null>("take_pending_deep_link");
}

export function onDeepLink(handler: (url: string) => void): Promise<UnlistenFn> {
  return listen<string>("app:deep-link", (event) => handler(event.payload));
}
