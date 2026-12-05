import { SvelteMap } from "svelte/reactivity";
import type { CollabPeer } from "../ipc/bindings/CollabPeer";
import type { RelPath } from "../ipc/bindings/RelPath";
import type { ShareStatus } from "../ipc/bindings/ShareStatus";
import { projectIdentityGet, projectIdentitySet } from "../ipc/identity";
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

function fallbackPeerId(): string {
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

const defaultPeerId = fallbackPeerId();
const defaultColor =
  PEER_COLORS[
    Math.abs([...defaultPeerId].reduce((acc, ch) => acc + ch.charCodeAt(0), 0)) % PEER_COLORS.length
  ] ?? "#1e66f5";

export const collab = $state<{
  project: string | null;
  status: ShareStatus | null;
  syncing: boolean;
  peerId: string;
  displayName: string;
  color: string;
  needsName: boolean;
  suggestedName: string;
}>({
  project: null,
  status: null,
  syncing: false,
  peerId: defaultPeerId,
  displayName: "",
  color: defaultColor,
  needsName: false,
  suggestedName: "",
});

export const remotePeers = new SvelteMap<string, CollabPeer>();

let syncTimer: ReturnType<typeof setTimeout> | undefined;
let cursorTimer: ReturnType<typeof setTimeout> | undefined;

export function isCollabReadOnly(): boolean {
  return !canEditRole(collab.status?.role);
}

async function resolveProjectIdentity(roomId: string): Promise<void> {
  try {
    const lookup = await projectIdentityGet(roomId);
    if (collab.status?.room_id !== roomId) return;
    if (lookup.identity) {
      collab.peerId = lookup.identity.peer_id;
      collab.displayName = lookup.identity.display_name;
      collab.color = lookup.identity.color;
      collab.needsName = false;
    } else {
      collab.suggestedName = lookup.last_display_name ?? "";
      collab.needsName = true;
    }
  } catch {
    // Keep fallback identity if storage is unavailable.
  }
}

export async function saveProjectIdentity(displayName: string): Promise<boolean> {
  const id = collab.project;
  const key = collab.status?.room_id ?? id;
  const trimmed = displayName.trim();
  if (!key || !trimmed) return false;
  try {
    const saved = await projectIdentitySet(key, trimmed);
    if (collab.project !== id) return false;
    collab.peerId = saved.peer_id;
    collab.displayName = saved.display_name;
    collab.color = saved.color;
    collab.needsName = false;
    return true;
  } catch (error) {
    showError(error);
    return false;
  }
}

export function startCollab(projectId: string): () => void {
  collab.project = projectId;
  collab.status = null;
  collab.syncing = false;
  collab.peerId = defaultPeerId;
  collab.displayName = "";
  collab.color = defaultColor;
  collab.needsName = false;
  collab.suggestedName = "";
  remotePeers.clear();

  let active = true;
  void shareStatus(projectId)
    .then((status) => {
      if (!active || collab.project !== projectId) return;
      collab.status = status;
      if (status) {
        void resolveProjectIdentity(status.room_id);
        void syncCollab();
      }
    })
    .catch(() => {
      // Non-shared or offline project stays usable locally.
    });

  const stops = [
    onCollabAwareness(({ project, peer }) => {
      if (!active || project !== collab.project) return;
      if (peer.peer_id === collab.peerId) return;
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
    clearTimeout(cursorTimer);
    collab.project = null;
    collab.status = null;
    collab.syncing = false;
    collab.needsName = false;
    remotePeers.clear();
    for (const stop of stops) void stop.then((unlisten) => unlisten());
  };
}

export async function createSharedRoom(serverUrl: string): Promise<boolean> {
  const id = collab.project;
  if (!id) return false;
  collab.syncing = true;
  try {
    const status = await shareCreate(id, serverUrl);
    if (collab.project !== id) return false;
    collab.status = status;
    void resolveProjectIdentity(status.room_id);
    return true;
  } catch (error) {
    showError(error);
    return false;
  } finally {
    if (collab.project === id) collab.syncing = false;
  }
}

export async function syncCollab(): Promise<void> {
  const id = collab.project;
  if (!id || !collab.status || collab.syncing) return;
  collab.syncing = true;
  try {
    const status = await shareSync(id);
    if (collab.project === id) collab.status = status;
  } catch (error) {
    showError(error);
  } finally {
    if (collab.project === id) collab.syncing = false;
  }
}

export async function leaveSharedRoom(): Promise<void> {
  const id = collab.project;
  if (!id) return;
  try {
    await shareLeave(id);
    if (collab.project !== id) return;
    collab.status = null;
    collab.needsName = false;
    remotePeers.clear();
  } catch (error) {
    showError(error);
  }
}

export function publishCursor(file: RelPath | null, head: number, anchor: number): void {
  const id = collab.project;
  if (!id || !collab.status) return;
  clearTimeout(cursorTimer);
  cursorTimer = setTimeout(() => {
    if (collab.project !== id || !collab.status) return;
    void shareAwareness(id, {
      peer_id: collab.peerId,
      display_name: collab.displayName || "Author",
      color: collab.color,
      file,
      head,
      anchor,
    }).catch(() => {
      // Ignore transient awareness errors while offline.
    });
  }, 120);
}
