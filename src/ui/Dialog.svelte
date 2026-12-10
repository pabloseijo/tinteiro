<script lang="ts">
  import type { Snippet } from "svelte";

  let {
    title,
    onclose,
    children,
    actions,
    wide = false,
  }: {
    title: string;
    onclose: () => void;
    children: Snippet;
    actions: Snippet;
    wide?: boolean;
  } = $props();

  let element: HTMLDialogElement;

  // The native dialog gives focus trapping and the Escape key for free.
  $effect(() => element.showModal());
</script>

<dialog bind:this={element} class:wide {onclose} aria-label={title}>
  <h2>{title}</h2>
  {@render children()}
  <div class="actions">{@render actions()}</div>
</dialog>

<style>
  dialog {
    width: min(400px, calc(100vw - 32px));
    padding: 20px 22px;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-lg);
    background: var(--editor);
    color: var(--text);
    box-shadow: var(--shadow-lg);
    animation: dialog-in 150ms cubic-bezier(0.2, 0, 0, 1);
  }

  .wide {
    width: min(620px, calc(100vw - 32px));
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 0.45);
    backdrop-filter: blur(3px);
  }

  @keyframes dialog-in {
    from {
      opacity: 0;
      transform: translateY(6px) scale(0.98);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  h2 {
    margin: 0 0 14px;
    font-size: 15px;
    font-weight: 600;
    letter-spacing: -0.01em;
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 18px;
  }
</style>
