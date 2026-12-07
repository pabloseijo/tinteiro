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

/** Dismisses the visible dialog and resolves its pending answer as cancelled. */
export function cancelDialog(): void {
  const current = dialog.ask;
  dialog.ask = null;
  if (current?.kind === "prompt") current.resolve(null);
  else if (current?.kind === "confirm") current.resolve(false);
}

export function promptText(title: string, action: string, value = ""): Promise<string | null> {
  cancelDialog();
  return new Promise((resolve) => {
    dialog.ask = { kind: "prompt", title, action, value, resolve };
  });
}

export function confirmAction(title: string, message: string, action: string): Promise<boolean> {
  cancelDialog();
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

export function showNotice(message: string): void {
  notice.text = message;
  clearTimeout(hideTimer);
  hideTimer = setTimeout(() => (notice.text = ""), 3500);
}
