<script lang="ts">
  import { t } from "../i18n/index.svelte";
  import { buffers, editor, openSource } from "../state/editor.svelte";

  let { onclose }: { onclose: () => void } = $props();

  let dialog = $state<HTMLDialogElement>();
  let lineInput = $state<HTMLInputElement>();
  let value = $state("");

  const activeBuffer = $derived(editor.active ? buffers.get(editor.active) : undefined);
  const totalLines = $derived(activeBuffer?.state.doc.lines ?? 1);
  const currentLine = $derived(
    activeBuffer ? activeBuffer.state.doc.lineAt(activeBuffer.state.selection.main.head).number : 1,
  );

  $effect(() => {
    dialog?.showModal();
    lineInput?.focus();
  });

  function submit(event: Event): void {
    event.preventDefault();
    if (!activeBuffer) {
      onclose();
      return;
    }
    const cleaned = value.trim().replace(/^:/, "");
    const parsed = Number.parseInt(cleaned, 10);
    if (!Number.isFinite(parsed)) {
      onclose();
      return;
    }
    const target = Math.max(1, Math.min(totalLines, parsed));
    onclose();
    void openSource(activeBuffer.path, target);
  }
</script>

<dialog bind:this={dialog} {onclose} aria-label={t("goToLine.title")}>
  <form onsubmit={submit}>
    <input
      bind:this={lineInput}
      type="text"
      inputmode="numeric"
      bind:value
      placeholder={t("goToLine.placeholder", { current: currentLine, total: totalLines })}
      aria-label={t("goToLine.title")}
    />
    <p class="hint">{t("goToLine.hint", { current: currentLine, total: totalLines })}</p>
  </form>
</dialog>

<style>
  dialog {
    width: min(380px, calc(100vw - 32px));
    padding: 0;
    margin-top: 14vh;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-lg);
    background: var(--editor);
    color: var(--text);
    box-shadow: var(--shadow-lg);
    overflow: hidden;
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 0.42);
    backdrop-filter: blur(3px);
  }

  form {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px;
  }

  input {
    width: 100%;
    height: 34px;
    padding: 0 10px;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius);
    background: var(--bg);
    color: var(--text);
    font-family: var(--mono);
    font-size: 13px;
  }

  input:focus {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 2px var(--accent-soft);
  }

  .hint {
    margin: 0;
    font-size: 11px;
    color: var(--text-muted);
  }
</style>
