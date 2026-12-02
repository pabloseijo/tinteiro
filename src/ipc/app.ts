import { invoke } from "@tauri-apps/api/core";
import type { AppInfo } from "./bindings/AppInfo";

export function getAppInfo(): Promise<AppInfo> {
  return invoke<AppInfo>("app_info");
}
