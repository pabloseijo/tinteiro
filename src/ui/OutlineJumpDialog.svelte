<script lang="ts">
  import { t } from "../i18n/index.svelte";
  import type { OutlineEntry } from "../ipc/bindings/OutlineEntry";
  import { openSource } from "../state/editor.svelte";

  let { outline, onclose }: { outline: OutlineEntry[] | undefined; onclose: () => void } = $props();

  let dialog = $state<HTMLDialogElement>();
  let searchInput = $state<HTMLInputElement>();
  let query = $state("");
  let selected = $state(0);

  $effect(() => {
    dialog?.showModal();
    searchInput?.focus();
  });

  const entries = $derived(outline ?? []);
  const baseLevel = $derived(entries.reduce((min, item) => Math.min(min, item.level), 4));

  const filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    if (!q) return entries;
    return entries.filter(
      (item) => item.title.toLowerCase().includes(q) || item.file.toLowerCase().includes(q),
    );
  });

  $effect(() => {
    if (selected >= filtered.length) selected = Math.max(0, filtered.length - 1);
  });

  function choose(item: OutlineEntry): void {
    onclose();
    void openSource(item.file, item.line);
  }

  function onDialogKeydown(event: KeyboardEvent): void {
    if (event.key === "ArrowDown") {
      event.preventDefault();
      if (filtered.length) selected = (selected + 1) % filtered.length;
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      if (filtered.length) selected = (selected - 1 + filtered.length) % filtered.length;
    } else if (event.key === "Enter") {
      const current = filtered[selected];
      if (!current) return;
      event.preventDefault();
      choose(current);
    }
  }
</script>

<dialog
  bind:this={dialog}
  {onclose}
  onkeydown={onDialogKeydown}
  aria-label={t("outlineJump.title")}
>
  <div class="header">
    <input
      bind:this={searchInput}
      type="search"
      bind:value={query}
      placeholder={t("outlineJump.placeholder")}
      aria-label={t("outlineJump.placeholder")}
    />
  </div>

  <div class="list" role="listbox">
    {#if filtered.length === 0}
      <p class="empty">{t("outlineJump.empty")}</p>
    {:else}
      {#each filtered as item, index (`${item.file}:${item.line}:${index}`)}
        <button
          type="button"
          class="row"
          class:active={index === selected}
          role="option"
          aria-selected={index === selected}
          style:padding-inline-start="{12 + 14 * Math.max(0, item.level - baseLevel)}px"
          onmouseenter={() => (selected = index)}
          onclick={() => choose(item)}
        >
          <span class="title">{item.title}</span>
          <span class="loc">{item.file}:{item.line}</span>
        </button>
      {/each}
    {/if}
  </div>
</dialog>

<style>
  dialog {
    width: min(540px, calc(100vw - 32px));
    padding: 0;
    margin-top: 12vh;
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

  .header {
    padding: 10px 12px;
    border-bottom: 1px solid var(--border);
  }

  input {
    width: 100%;
    height: 32px;
    padding: 0 10px;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-sm);
    background: var(--bg-subtle);
    color: var(--text);
    font: inherit;
  }

  .list {
    max-height: 340px;
    overflow: auto;
    padding: 4px;
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    width: 100%;
    min-height: 32px;
    padding-inline-end: 10px;
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  .row.active {
    background: var(--accent-soft);
  }

  .title {
    font-weight: 500;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .loc {
    flex-shrink: 0;
    color: var(--text-muted);
    font-size: 11px;
    font-variant-numeric: tabular-nums;
  }

  .empty {
    margin: 20px 12px;
    text-align: center;
    color: var(--text-muted);
  }
</style>
