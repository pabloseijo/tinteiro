<script lang="ts">
  import { t } from "../i18n/index.svelte";
  import type { RelPath } from "../ipc/bindings/RelPath";
  import type { TreeEntry } from "../ipc/bindings/TreeEntry";
  import { openSource } from "../state/editor.svelte";
  import { session } from "../state/session.svelte";
  import Icon from "./Icon.svelte";

  let { onclose }: { onclose: () => void } = $props();

  let dialog = $state<HTMLDialogElement>();
  let searchInput = $state<HTMLInputElement>();
  let query = $state("");
  let selected = $state(0);

  $effect(() => {
    dialog?.showModal();
    searchInput?.focus();
  });

  function collectFiles(entries: TreeEntry[], out: RelPath[] = []): RelPath[] {
    for (const entry of entries) {
      if (entry.is_dir) {
        collectFiles(entry.children, out);
      } else {
        out.push(entry.path);
      }
    }
    return out;
  }

  function scoreFile(path: string, q: string): number {
    const lower = path.toLowerCase();
    const slash = lower.lastIndexOf("/");
    const name = slash === -1 ? lower : lower.slice(slash + 1);
    const isTex = /\.(tex|ltx|bib|cls|sty)$/.test(name) ? 10 : 0;
    if (!q) return isTex;
    if (name === q) return 1000 + isTex;
    if (name.startsWith(q)) return 500 + isTex;
    if (name.includes(q)) return 250 + isTex;
    if (lower.includes(q)) return 100 + isTex;
    // Subsequence fuzzy match across the full path.
    let qi = 0;
    for (let i = 0; i < lower.length && qi < q.length; i++) {
      if (lower[i] === q[qi]) qi++;
    }
    return qi === q.length ? 50 + isTex : -1;
  }

  const allFiles = $derived(session.project ? collectFiles(session.project.tree) : []);

  const filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return allFiles
      .map((path) => ({ path, score: scoreFile(path, q) }))
      .filter((item) => item.score >= 0)
      .sort((a, b) => b.score - a.score || a.path.localeCompare(b.path))
      .map((item) => item.path);
  });

  $effect(() => {
    if (selected >= filtered.length) selected = Math.max(0, filtered.length - 1);
  });

  function choose(path: RelPath): void {
    onclose();
    void openSource(path);
  }

  function splitPath(path: string): { name: string; dir: string } {
    const slash = path.lastIndexOf("/");
    return slash === -1
      ? { name: path, dir: "" }
      : { name: path.slice(slash + 1), dir: path.slice(0, slash) };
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

<dialog bind:this={dialog} {onclose} onkeydown={onDialogKeydown} aria-label={t("quickOpen.title")}>
  <div class="header">
    <input
      bind:this={searchInput}
      type="search"
      bind:value={query}
      placeholder={t("quickOpen.placeholder")}
      aria-label={t("quickOpen.placeholder")}
    />
  </div>

  <div class="list" role="listbox">
    {#if filtered.length === 0}
      <p class="empty">{t("quickOpen.empty")}</p>
    {:else}
      {#each filtered as path, index (path)}
        {@const parts = splitPath(path)}
        <button
          type="button"
          class="row"
          class:active={index === selected}
          role="option"
          aria-selected={index === selected}
          onmouseenter={() => (selected = index)}
          onclick={() => choose(path)}
        >
          <Icon name={/\.(tex|ltx|bib)$/i.test(parts.name) ? "fileText" : "file"} size={14} />
          <span class="name">{parts.name}</span>
          {#if parts.dir}
            <span class="dir">{parts.dir}</span>
          {/if}
        </button>
      {/each}
    {/if}
  </div>
</dialog>

<style>
  dialog {
    width: min(520px, calc(100vw - 32px));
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
    max-height: 320px;
    overflow: auto;
    padding: 4px;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    height: 32px;
    padding: 0 10px;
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

  .name {
    font-weight: 500;
    white-space: nowrap;
  }

  .dir {
    color: var(--text-muted);
    font-size: 12px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .empty {
    margin: 20px 12px;
    text-align: center;
    color: var(--text-muted);
  }
</style>
