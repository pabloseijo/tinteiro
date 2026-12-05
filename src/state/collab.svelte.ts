import { SvelteMap } from "svelte/reactivity";
import type { CollabPeer } from "../ipc/bindings/CollabPeer";
import type { RelPath } from "../ipc/bindings/RelPath";
import type { ShareStatus } from "../ipc/bindings/ShareStatus";
import {
  onCollabAwareness,
  onCollabRemoteUpdate,
  shareAwareness,
  shareCreate,
  shareLeave,
  shareStatus,
  shareSync,
} from "../ipc/share";
import { canEditRole } from "./collabUtils";
import { showError } from "./feedback.svelte";

const PEER_COLORS = ["#1e66f5", "#40a02b", "#df8e1d", "#8839ef", "#d20f39", "#179299"];

function localPeerId(): string {
  const key = "tinteiro.localPeerId";
  try {
    const existing = localStorage.getItem(key);
    if (existing) return existing;
    const created = `peer-${Math.random().toString(36).slice(2, 10)}`;
    localStorage.setItem(key, created);
    return created;
  } catch {
    return `peer-${Math.random().toString(36).slice(2, 10)}`;
  }
}

export const selfPeerId = localPeerId();
export const selfColor =
  PEER_COLORS[
    Math.abs([...selfPeerId].reduce((acc, ch) => acc + ch.charCodeAt(0), 0)) % PEER_COLORS.length
  ] ?? "#1e66f5";

export const collab = $state<{
  project: string | null;
  status: ShareStatus | null;
  syncing: boolean;
  displayName: string;
}>({
  project: null,
  status: null,
  syncing: false,
  displayName: "Author",
});

export const remotePeers = new SvelteMap<string, CollabPeer>();

let syncTimer: ReturnType<typeof setTimeout> | undefined;

export function isCollabReadOnly(): boolean {
  return !canEditRole(collab.status?.role);
}

export function startCollab(projectId: string): () => void {
  collab.project = projectId;
  collab.status = null;
  collab.syncing = false;
  remotePeers.clear();

  let active = true;
  void shareStatus(projectId)
    .then((status) => {
      if (!active || collab.project !== projectId) return;
      collab.status = status;
      if (status) void syncCollab();
    })
    .catch(() => {
      // Non-shared or offline project stays usable locally.
    });

  const stops = [
    onCollabAwareness(({ project, peer }) => {
      if (!active || project !== collab.project) return;
      if (peer.peer_id === selfPeerId) return;
      remotePeers.set(peer.peer_id, peer);
    }),
    onCollabRemoteUpdate(({ project }) => {
      if (!active || project !== collab.project) return;
      clearTimeout(syncTimer);
      syncTimer = setTimeout(() => {
        if (active && collab.project === project) void syncCollab();
      }, 250);
    }),
  ];

  return () => {
    active = false;
    clearTimeout(syncTimer);
    collab.project = null;
    collab.status = null;
    collab.syncing = false;
    remotePeers.clear();
    for (const stop of stops) void stop.then((unlisten) => unlisten());
  };
}

export async function createSharedRoom(serverUrl: string): Promise<boolean> {
  const id = collab.project;
  if (!id) return false;
  collab.syncing = true;
  try {
    collab.status = await shareCreate(id, serverUrl);
    return true;
  } catch (error) {
    showError(error);
    return false;
  } finally {
    collab.syncing = false;
  }
}

export async function syncCollab(): Promise<void> {
  const id = collab.project;
  if (!id || !collab.status || collab.syncing) return;
  collab.syncing = true;
  try {
    collab.status = await shareSync(id);
  } catch (error) {
    showError(error);
  } finally {
    collab.syncing = false;
  }
}

export async function leaveSharedRoom(): Promise<void> {
  const id = collab.project;
  if (!id) return;
  try {
    await shareLeave(id);
    collab.status = null;
    remotePeers.clear();
  } catch (error) {
    showError(error);
  }
}

export function publishCursor(file: RelPath | null, head: number, anchor: number): void {
  const id = collab.project;
  if (!id || !collab.status) return;
  void shareAwareness(id, {
    peer_id: selfPeerId,
    display_name: collab.displayName,
    color: selfColor,
    file,
    head,
    anchor,
  }).catch(() => {
    // Ignore transient awareness errors while offline.
  });
}
