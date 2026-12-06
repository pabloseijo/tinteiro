<script lang="ts">
  import type { Snippet } from "svelte";

  let {
    variant = "default",
    disabled = false,
    onclick,
    children,
  }: {
    variant?: "default" | "primary";
    disabled?: boolean;
    onclick?: (event: MouseEvent) => void;
    children: Snippet;
  } = $props();
</script>

<button type="button" class={variant} {disabled} {onclick}>{@render children()}</button>

<style>
  button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    height: 28px;
    padding: 0 11px;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-sm);
    background: var(--editor);
    color: var(--text);
    font: inherit;
    font-weight: 500;
    cursor: pointer;
    box-shadow: var(--shadow-xs);
    transition:
      background-color var(--ease),
      border-color var(--ease),
      color var(--ease),
      box-shadow var(--ease),
      transform var(--ease);
  }

  button:hover:not(:disabled) {
    background: var(--bg-subtle);
    border-color: color-mix(in srgb, var(--border-strong) 70%, var(--text-muted));
  }

  button:active:not(:disabled) {
    transform: translateY(0.5px);
  }

  button:disabled {
    opacity: 0.55;
    color: var(--text-faint);
    box-shadow: none;
    cursor: default;
  }

  .primary {
    border-color: transparent;
    background: var(--accent);
    color: var(--on-accent);
    box-shadow: var(--shadow-xs);
  }

  .primary:hover:not(:disabled) {
    border-color: transparent;
    background: var(--accent-hover);
    box-shadow: var(--shadow-sm);
  }
</style>
