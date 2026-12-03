<script lang="ts">
  import { t, type Key } from "../i18n/index.svelte";
  import type { Diagnostic } from "../ipc/bindings/Diagnostic";
  import type { Severity } from "../ipc/bindings/Severity";
  import { build } from "../state/compile.svelte";
  import { openSource } from "../state/editor.svelte";
  import { expanded, session } from "../state/session.svelte";

  const labels = {
    error: "compile.errors",
    warning: "compile.warnings",
    info: "compile.info",
  } satisfies Record<Severity, Key>;
  const levels = ["error", "warning", "info"] as const;
  let active = $state<Severity>("error");
  const groups = $derived({
    error: build.diagnostics.filter(({ severity }) => severity === "error"),
    warning: build.diagnostics.filter(({ severity }) => severity === "warning"),
    info: build.diagnostics.filter(({ severity }) => severity === "info"),
  });

  async function jump(item: Diagnostic): Promise<void> {
    const project = session.project?.id;
    if (!item.file || !(await openSource(item.file, item.line)) || session.project?.id !== project)
      return;
    session.selected = item.file;
    for (let at = item.file.indexOf("/"); at >= 0; at = item.file.indexOf("/", at + 1)) {
      expanded.add(item.file.slice(0, at));
    }
  }
</script>

<section class="log" aria-label={t("compile.logs")}>
  <div class="filters" role="group" aria-label={t("compile.logs")}>
    {#each levels as level (level)}
      <button type="button" aria-pressed={active === level} onclick={() => (active = level)}>
        {t(labels[level])} <span class={level}>{groups[level].length}</span>
      </button>
    {/each}
  </div>
  <div class="body">
    {#snippet contents(item: Diagnostic)}
      {#if item.file}
        <strong>{item.file}{item.line === null ? "" : `:${item.line}`}</strong>
      {/if}
      <span>{item.message}</span>
      {#if item.excerpt !== null}<code>{item.excerpt}</code>{/if}
    {/snippet}
    {#if groups[active].length}
      <ul>
        {#each groups[active] as item (item)}
          <li class={active}>
            {#if item.file}
              <button type="button" class="diagnostic" onclick={() => jump(item)}>
                {@render contents(item)}
              </button>
            {:else}
              <div class="diagnostic">{@render contents(item)}</div>
            {/if}
          </li>
        {/each}
      </ul>
    {:else}
      <p>{t("compile.emptyDiagnostics")}</p>
    {/if}
    <details>
      <summary>{t("compile.rawLog")}</summary>
      <pre>{build.rawLog || t("compile.emptyLog")}</pre>
    </details>
  </div>
</section>

<style>
  .log {
    height: 100%;
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    min-width: 0;
    color: var(--text);
    background: var(--panel);
  }

  .filters {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    padding: 4px 8px;
    border-bottom: 1px solid var(--border);
  }

  button {
    border: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }

  .filters button {
    padding: 4px 8px;
    border: 1px solid transparent;
    border-radius: 6px;
  }

  .filters button[aria-pressed="true"] {
    border-color: var(--border-strong);
    background: var(--editor);
  }

  .filters span {
    margin-inline-start: 4px;
    font-variant-numeric: tabular-nums;
    font-weight: 600;
  }

  .filters .error,
  li.error strong {
    color: var(--error);
  }
  .filters .warning,
  li.warning strong {
    color: var(--warning);
  }
  .filters .info,
  li.info strong {
    color: var(--accent);
  }

  .body {
    overflow: auto;
  }

  ul {
    list-style: none;
    padding: 0;
    margin: 0;
  }

  li {
    border-bottom: 1px solid var(--border);
  }

  .diagnostic {
    display: grid;
    gap: 4px;
    width: 100%;
    padding: 8px 12px;
    text-align: start;
    overflow-wrap: anywhere;
  }

  button.diagnostic:hover {
    background: var(--accent-soft);
  }

  code,
  pre {
    font-family: "JetBrains Mono", Consolas, monospace;
    font-size: 0.9em;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    color: var(--text-muted);
  }

  p,
  details {
    margin: 0;
    padding: 10px 12px;
  }

  summary {
    cursor: pointer;
  }
</style>
