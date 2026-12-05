import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { CollabPeer } from "./bindings/CollabPeer";
import type { ProjectSnapshot } from "./bindings/ProjectSnapshot";
import type { ShareStatus } from "./bindings/ShareStatus";

export function shareStatus(id: string): Promise<ShareStatus | null> {
  return invoke("share_status", { id });
}

export function shareCreate(id: string, serverUrl: string): Promise<ShareStatus> {
  return invoke("share_create", { id, serverUrl });
}

export function shareJoin(inviteUrl: string, destination: string): Promise<ProjectSnapshot> {
  return invoke("share_join", { inviteUrl, destination });
}

export function shareSync(id: string): Promise<ShareStatus> {
  return invoke("share_sync", { id });
}

export function shareLeave(id: string): Promise<void> {
  return invoke("share_leave", { id });
}

export function shareAwareness(id: string, peer: CollabPeer): Promise<void> {
  return invoke("share_awareness", { id, peer });
}

export function onCollabAwareness(
  handler: (payload: { project: string; peer: CollabPeer }) => void,
): Promise<UnlistenFn> {
  return listen<{ project: string; peer: CollabPeer }>("collab:awareness", (event) =>
    handler(event.payload),
  );
}

export function onCollabRemoteUpdate(
  handler: (payload: { project: string }) => void,
): Promise<UnlistenFn> {
  return listen<{ project: string }>("collab:remote_update", (event) => handler(event.payload));
}
