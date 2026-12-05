<script lang="ts" module>
  import type { IconName } from "./Icon.svelte";

  export type MenuItem =
    "separator" | { label: string; icon?: IconName; checked?: boolean; onclick: () => void };

  /** Where a menu opened from `element` should appear. */
  export function below(element: Element): { x: number; y: number } {
    const box = element.getBoundingClientRect();
    return { x: box.left, y: box.bottom + 4 };
  }
</script>

<script lang="ts">
  import Icon from "./Icon.svelte";

  let { items, x, y, onclose }: { items: MenuItem[]; x: number; y: number; onclose: () => void } =
    $props();

  let element: HTMLDivElement;

  // Measured after rendering, so a menu opened near an edge stays inside the window.
  $effect(() => {
    const box = element.getBoundingClientRect();
    element.style.left = `${Math.max(4, Math.min(x, innerWidth - box.width - 4))}px`;
    element.style.top = `${Math.max(4, Math.min(y, innerHeight - box.height - 4))}px`;
  });

  function choose(item: Exclude<MenuItem, "separator">) {
    onclose();
    item.onclick();
  }
</script>

<svelte:window
  onpointerdown={(event) => {
    if (!element.contains(event.target as Node)) onclose();
  }}
  onkeydown={(event) => {
    if (event.key === "Escape") onclose();
  }}
/>

<div class="menu" role="menu" bind:this={element}>
  {#each items as item, index (index)}
    {#if item === "separator"}
      <hr />
    {:else}
      <button type="button" role="menuitem" onclick={() => choose(item)}>
        <span class="mark">
          {#if item.checked}<Icon name="check" />{:else if item.icon}<Icon name={item.icon} />{/if}
        </span>
        {item.label}
      </button>
    {/if}
  {/each}
</div>

<style>
  .menu {
    position: fixed;
    z-index: 30;
    min-width: 208px;
    padding: 4px;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-elevated);
    box-shadow: var(--shadow-md);
    backdrop-filter: blur(8px);
  }

  button {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    height: 28px;
    padding: 0 8px;
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition: background-color var(--ease);
  }

  button:hover {
    background: var(--accent-soft);
  }

  .mark {
    display: grid;
    place-items: center;
    width: 16px;
    color: var(--text-muted);
  }

  hr {
    margin: 4px 2px;
    border: 0;
    border-top: 1px solid var(--border);
  }
</style>
