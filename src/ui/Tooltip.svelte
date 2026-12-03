<script lang="ts">
  import type { Snippet } from "svelte";

  let { text, children }: { text: string; children: Snippet } = $props();
</script>

<span class="tip" data-tip={text}>{@render children()}</span>

<style>
  .tip {
    position: relative;
    display: inline-flex;
  }

  .tip:hover::after {
    content: attr(data-tip);
    position: absolute;
    top: calc(100% + 6px);
    left: 50%;
    transform: translateX(-50%);
    z-index: 20;
    padding: 2px 8px;
    border-radius: 4px;
    background: var(--text);
    color: var(--editor);
    font-size: 12px;
    white-space: nowrap;
    pointer-events: none;
    animation: tip-in 0s 0.5s backwards;
  }

  @keyframes tip-in {
    from {
      opacity: 0;
    }
  }
</style>
