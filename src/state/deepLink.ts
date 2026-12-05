export type DeepLinkAction =
  | { kind: "join"; url: string }
  | { kind: "vault"; url: string }
  | { kind: "template"; templateId: string };

const SAFE_TEMPLATE_ID = /^[a-zA-Z0-9:_-]{1,64}$/;

/**
 * Validates and parses a `tinteiro://` OS deep-link URL into a typed action.
 * Never logs or exposes secrets; rejects unknown schemes, hosts, or unsafe IDs.
 */
export function parseDeepLink(raw: string): DeepLinkAction | null {
  const trimmed = raw.trim();
  if (!trimmed.toLowerCase().startsWith("tinteiro://")) return null;

  const rest = trimmed.slice("tinteiro://".length);
  const slashIdx = rest.indexOf("/");
  const host = (slashIdx === -1 ? rest : rest.slice(0, slashIdx)).toLowerCase();
  const pathAndMore = slashIdx === -1 ? "" : rest.slice(slashIdx + 1);

  if (host === "join") {
    if (!trimmed.includes("#") || pathAndMore.length < 3) return null;
    return { kind: "join", url: trimmed };
  }

  if (host === "vault") {
    if (!trimmed.includes("#") || pathAndMore.length < 3) return null;
    return { kind: "vault", url: trimmed };
  }

  if (host === "template") {
    const cleanPath = pathAndMore.split(/[?#]/)[0] ?? "";
    let decoded: string;
    try {
      decoded = decodeURIComponent(cleanPath).replace(/^\/+|\/+$/g, "");
    } catch {
      return null;
    }
    if (!SAFE_TEMPLATE_ID.test(decoded)) return null;
    return { kind: "template", templateId: decoded };
  }

  return null;
}
