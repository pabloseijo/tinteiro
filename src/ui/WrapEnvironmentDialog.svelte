<script lang="ts">
  import { t } from "../i18n/index.svelte";

  const ENVIRONMENTS = [
    "equation",
    "equation*",
    "align",
    "align*",
    "gather*",
    "figure",
    "table",
    "itemize",
    "enumerate",
    "center",
    "quote",
    "proof",
    "theorem",
    "lemma",
    "definition",
    "corollary",
    "frame",
    "tikzpicture",
    "lstlisting",
    "verbatim",
    "minipage",
    "abstract",
    "cases",
    "bmatrix",
    "pmatrix",
  ];

  let { onwrap, onclose }: { onwrap: (env: string) => void; onclose: () => void } = $props();

  let dialog = $state<HTMLDialogElement>();
  let input = $state<HTMLInputElement>();
  let query = $state("");
  let selected = $state(0);

  $effect(() => {
    dialog?.showModal();
    input?.focus();
  });

  const matches = $derived.by(() => {
    const q = query.trim().toLowerCase();
    if (!q) return ENVIRONMENTS;
    return ENVIRONMENTS.filter((env) => env.toLowerCase().includes(q));
  });

  $effect(() => {
    if (selected >= matches.length) selected = Math.max(0, matches.length - 1);
  });

  function choose(env: string): void {
    const trimmed = env.trim();
    onclose();
    if (trimmed) onwrap(trimmed);
  }

  function onDialogKeydown(event: KeyboardEvent): void {
    if (event.key === "ArrowDown") {
      event.preventDefault();
      if (matches.length) selected = (selected + 1) % matches.length;
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      if (matches.length) selected = (selected - 1 + matches.length) % matches.length;
    } else if (event.key === "Enter") {
      event.preventDefault();
      const target = matches[selected] ?? query.trim();
      if (target) choose(target);
    }
  }
</script>

<dialog bind:this={dialog} {onclose} onkeydown={onDialogKeydown} aria-label={t("wrapEnv.title")}>
  <div class="header">
    <input
      bind:this={input}
      type="search"
      bind:value={query}
      placeholder={t("wrapEnv.placeholder")}
      aria-label={t("wrapEnv.placeholder")}
    />
  </div>
  <div class="list" role="listbox">
    {#each matches as env, index (env)}
      <button
        type="button"
        class="row"
        class:active={index === selected}
        role="option"
        aria-selected={index === selected}
        onmouseenter={() => (selected = index)}
        onclick={() => choose(env)}
      >
        <code>\begin&#123;{env}&#125;</code>
      </button>
    {/each}
    {#if matches.length === 0 && query.trim()}
      <button type="button" class="row active" onclick={() => choose(query.trim())}>
        <code>\begin&#123;{query.trim()}&#125;</code>
      </button>
    {/if}
  </div>
</dialog>

<style>
  dialog {
    width: min(400px, calc(100vw - 32px));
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
    border-radius: var(--radius);
    background: var(--bg);
    color: var(--text);
    font-family: var(--mono);
    font-size: 13px;
  }

  input:focus {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 2px var(--accent-soft);
  }

  .list {
    max-height: 280px;
    overflow-y: auto;
    padding: 6px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .row {
    display: flex;
    align-items: center;
    width: 100%;
    padding: 6px 10px;
    border: 0;
    border-radius: var(--radius);
    background: transparent;
    color: var(--text);
    text-align: left;
    cursor: pointer;
  }

  .row.active {
    background: var(--accent-soft);
    color: var(--accent);
  }

  code {
    font-family: var(--mono);
    font-size: 12px;
  }
</style>
