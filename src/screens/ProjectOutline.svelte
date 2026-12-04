<script lang="ts">
  import { t } from "../i18n/index.svelte";
  import type { OutlineEntry } from "../ipc/bindings/OutlineEntry";
  import { openSource } from "../state/editor.svelte";
  import Icon from "../ui/Icon.svelte";

  let { outline }: { outline: OutlineEntry[] | undefined } = $props();
  let expanded = $state(true);
  const baseLevel = $derived(outline?.reduce((min, item) => Math.min(min, item.level), 4) ?? 0);
</script>

<details class="outline" bind:open={expanded}>
  <summary>
    <Icon name={expanded ? "chevronDown" : "chevronRight"} />
    {t("outline.title")}
  </summary>
  {#if outline?.length}
    <ul>
      {#each outline as item, index (index)}
        <li>
          <button
            type="button"
            title={`${item.title} — ${item.file}:${item.line}`}
            style:padding-inline-start="{12 + 12 * (item.level - baseLevel)}px"
            onclick={() => openSource(item.file, item.line)}
          >
            {item.title}
          </button>
        </li>
      {/each}
    </ul>
  {:else}
    <p>{t(outline ? "outline.empty" : "outline.loading")}</p>
  {/if}
</details>

<style>
  .outline {
    flex: none;
    max-height: 45%;
    overflow: auto;
    border-top: 1px solid var(--border);
  }

  summary {
    position: sticky;
    top: 0;
    z-index: 1;
    display: flex;
    align-items: center;
    gap: 6px;
    min-height: 30px;
    padding: 0 8px;
    list-style: none;
    background: var(--panel);
    color: var(--text-muted);
    font-weight: 600;
    cursor: pointer;
  }

  summary::-webkit-details-marker {
    display: none;
  }

  ul {
    margin: 0 0 4px;
    padding: 0;
    list-style: none;
  }

  button {
    display: block;
    width: 100%;
    min-height: 26px;
    overflow: hidden;
    padding-inline-end: 8px;
    border: 0;
    background: transparent;
    color: var(--text);
    font: inherit;
    text-align: start;
    text-overflow: ellipsis;
    white-space: nowrap;
    cursor: pointer;
  }

  button:hover,
  button:focus-visible {
    background: var(--accent-soft);
  }

  button:focus-visible {
    outline-offset: -2px;
  }

  p {
    margin: 4px 12px 10px;
    color: var(--text-muted);
  }
</style>
