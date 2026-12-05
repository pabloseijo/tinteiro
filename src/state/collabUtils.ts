import type { ShareRole } from "../ipc/bindings/ShareRole";

export const DEFAULT_SYNC_SERVER = "http://127.0.0.1:8787";
const SYNC_SERVER_KEY = "tinteiro.syncServerUrl";

export interface ParsedInviteMeta {
  roomId: string;
  role: ShareRole;
  redacted: string;
}

/** Validates a `tinteiro://join/...#<role>:<key>:<token>` invite URL and returns redacted metadata. */
export function parseInviteMeta(raw: string): ParsedInviteMeta | null {
  const trimmed = raw.trim();
  if (!trimmed.startsWith("tinteiro://join/")) return null;
  const rest = trimmed.slice("tinteiro://join/".length);
  const hashIdx = rest.indexOf("#");
  if (hashIdx < 0) return null;
  const pathPart = rest.slice(0, hashIdx);
  const fragment = rest.slice(hashIdx + 1);
  const slashIdx = pathPart.indexOf("/");
  if (slashIdx <= 0) return null;
  const serverB64 = pathPart.slice(0, slashIdx);
  const roomId = pathPart.slice(slashIdx + 1);
  if (!roomId || !/^[A-Za-z0-9_-]+$/.test(roomId)) return null;

  const parts = fragment.split(":");
  if (parts.length !== 3) return null;
  const [roleRaw, keyB64, token] = parts;
  if (!keyB64 || !token) return null;
  if (
    roleRaw !== "admin" &&
    roleRaw !== "editor" &&
    roleRaw !== "commenter" &&
    roleRaw !== "viewer"
  ) {
    return null;
  }
  return {
    roomId,
    role: roleRaw,
    redacted: `tinteiro://join/${serverB64}/${roomId}#${roleRaw}:[redacted]`,
  };
}

/** Redacts any `#fragment` secret from an invite link before logging or displaying. */
export function redactInviteUrl(raw: string): string {
  const parsed = parseInviteMeta(raw);
  if (parsed) return parsed.redacted;
  const hashIdx = raw.indexOf("#");
  return hashIdx >= 0 ? `${raw.slice(0, hashIdx)}#[redacted]` : raw;
}

export function readSyncServerUrl(): string {
  try {
    const stored = localStorage.getItem(SYNC_SERVER_KEY)?.trim();
    if (stored && (stored.startsWith("http://") || stored.startsWith("https://"))) {
      return stored.replace(/\/+$/, "");
    }
  } catch {
    // Fallback to default URL if storage is unavailable.
  }
  return DEFAULT_SYNC_SERVER;
}

export function setSyncServerUrl(url: string): void {
  const clean = url.trim().replace(/\/+$/, "");
  try {
    if (!clean) localStorage.removeItem(SYNC_SERVER_KEY);
    else localStorage.setItem(SYNC_SERVER_KEY, clean);
  } catch {
    // Setting still applies in memory.
  }
}

export function canEditRole(role: ShareRole | null | undefined): boolean {
  return !role || role === "admin" || role === "editor";
}
