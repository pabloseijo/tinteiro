import { errorText } from "../i18n/index.svelte";

type Ask =
  | {
      kind: "prompt";
      title: string;
      action: string;
      value: string;
      resolve: (v: string | null) => void;
    }
  | {
      kind: "confirm";
      title: string;
      message: string;
      action: string;
      resolve: (v: boolean) => void;
    };

/** The question currently on screen, if any. */
export const dialog = $state<{ ask: Ask | null }>({ ask: null });

export function promptText(title: string, action: string, value = ""): Promise<string | null> {
  return new Promise((resolve) => {
    dialog.ask = { kind: "prompt", title, action, value, resolve };
  });
}

export function confirmAction(title: string, message: string, action: string): Promise<boolean> {
  return new Promise((resolve) => {
    dialog.ask = { kind: "confirm", title, message, action, resolve };
  });
}

export const notice = $state({ text: "" });
let hideTimer: ReturnType<typeof setTimeout> | undefined;

export function showError(error: unknown): void {
  notice.text = errorText(error);
  clearTimeout(hideTimer);
  hideTimer = setTimeout(() => (notice.text = ""), 6000);
}
