<script lang="ts">
  import type { Snippet } from "svelte";

  let {
    title,
    onclose,
    children,
    actions,
  }: { title: string; onclose: () => void; children: Snippet; actions: Snippet } = $props();

  let element: HTMLDialogElement;

  // The native dialog gives focus trapping and the Escape key for free.
  $effect(() => element.showModal());
</script>

<dialog bind:this={element} {onclose} aria-label={title}>
  <h2>{title}</h2>
  {@render children()}
  <div class="actions">{@render actions()}</div>
</dialog>

<style>
  dialog {
    width: 380px;
    padding: 20px;
    border: 1px solid var(--border-strong);
    border-radius: 10px;
    background: var(--editor);
    color: var(--text);
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 0.4);
  }

  h2 {
    margin: 0 0 12px;
    font-size: 16px;
    font-weight: 600;
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 16px;
  }
</style>
