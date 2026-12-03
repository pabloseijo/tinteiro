<script lang="ts">
  import type { Snippet } from "svelte";

  let { children }: { children: Snippet } = $props();
</script>

<span class="badge">{@render children()}</span>

<style>
  .badge {
    display: inline-block;
    padding: 0 6px;
    border-radius: 9px;
    background: var(--accent-soft);
    color: var(--text);
    font-size: 11px;
    line-height: 18px;
  }
</style>
