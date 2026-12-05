import { invoke } from "@tauri-apps/api/core";
import type { ProjectSnapshot } from "./bindings/ProjectSnapshot";
import type { VaultStatus } from "./bindings/VaultStatus";

export function vaultStatus(): Promise<VaultStatus | null> {
  return invoke("vault_status");
}

export function vaultCreate(serverUrl: string, syncRoot?: string | null): Promise<VaultStatus> {
  return invoke("vault_create", { serverUrl, syncRoot: syncRoot ?? null });
}

export function vaultConnect(syncLink: string, syncRoot?: string | null): Promise<VaultStatus> {
  return invoke("vault_connect", { syncLink, syncRoot: syncRoot ?? null });
}

export function vaultPublishProject(projectPath: string): Promise<VaultStatus> {
  return invoke("vault_publish_project", { projectPath });
}

export function vaultPullProject(roomId: string): Promise<ProjectSnapshot> {
  return invoke("vault_pull_project", { roomId });
}

export function vaultDisconnect(): Promise<void> {
  return invoke("vault_disconnect");
}
