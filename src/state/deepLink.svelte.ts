import { parseDeepLink, type DeepLinkAction } from "./deepLink";

export const deepLinkState = $state<{ pending: DeepLinkAction | null }>({
  pending: null,
});

export function queueDeepLink(raw: string): DeepLinkAction | null {
  const parsed = parseDeepLink(raw);
  if (parsed) deepLinkState.pending = parsed;
  return parsed;
}

export function consumeDeepLink(): DeepLinkAction | null {
  const next = deepLinkState.pending;
  deepLinkState.pending = null;
  return next;
}
