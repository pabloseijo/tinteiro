<script lang="ts">
  import type { Snippet } from "svelte";
  import Button from "./Button.svelte";
  import IconButton from "./IconButton.svelte";
  import Menu, { below, type MenuItem } from "./Menu.svelte";

  let {
    items,
    moreLabel,
    onclick,
    children,
  }: { items: MenuItem[]; moreLabel: string; onclick: () => void; children: Snippet } = $props();

  let menu = $state<{ x: number; y: number } | null>(null);
</script>

<span class="split">
  <Button variant="primary" {onclick}>{@render children()}</Button>
  <IconButton
    icon="chevronDown"
    label={moreLabel}
    onclick={(event) => (menu = below(event.currentTarget as Element))}
  />
</span>
{#if menu}
  <Menu {items} {...menu} onclose={() => (menu = null)} />
{/if}

<style>
  .split {
    display: inline-flex;
    align-items: center;
    gap: 2px;
  }
</style>
