<script lang="ts">
  import { t } from "../i18n/index.svelte";
  import {
    buffers,
    closeBuffer,
    editor,
    recoverBuffer,
    selectBuffer,
  } from "../state/editor.svelte";
  import Button from "../ui/Button.svelte";
  import IconButton from "../ui/IconButton.svelte";
  import EditorSurface from "./EditorSurface.svelte";

  const active = $derived(editor.active === null ? undefined : buffers.get(editor.active));
  let surface = $state<EditorSurface>();
  let recovering = $state(false);

  async function recover(entry: (typeof editor.recovery)[number], restore: boolean) {
    recovering = true;
    try {
      await recoverBuffer(entry, restore);
    } finally {
      recovering = false;
    }
  }

  function shortcut(event: KeyboardEvent) {
    if (!(event.metaKey || event.ctrlKey) || event.altKey || event.key.toLowerCase() !== "s")
      return;
    if (!active) return;
    event.preventDefault();
    void active.save();
  }
</script>

<svelte:window onkeydown={shortcut} />
<section class="pane" aria-label={t("editor.title")}>
  {#each editor.recovery as entry (entry.rel)}
    <div class="banner">
      <span>{t("editor.recovery", { path: entry.rel })}</span>
      <Button disabled={recovering} variant="primary" onclick={() => recover(entry, true)}>
        {t("editor.recover")}
      </Button>
      <Button disabled={recovering} onclick={() => recover(entry, false)}>
        {t("editor.discard")}
      </Button>
    </div>
  {/each}
  {#if buffers.size}
    <div class="bar">
      <div class="tabs" role="group" aria-label={t("editor.openFiles")}>
        {#each buffers.values() as buffer (buffer.path)}
          <div class="tab" class:current={buffer === active}>
            <button
              type="button"
              class="file"
              aria-pressed={buffer === active}
              title={buffer.path}
              onclick={() => selectBuffer(buffer)}
            >
              <span>{buffer.name}</span>
              {#if buffer.dirty}
                <span class="dot" role="img" aria-label={t("editor.unsaved")}></span>
              {/if}
            </button>
            <IconButton
              icon="x"
              label={t("editor.closeFile", { name: buffer.name })}
              onclick={() => closeBuffer(buffer)}
            />
          </div>
        {/each}
      </div>
      {#if active}
        <div class="actions">
          <IconButton icon="search" label={t("editor.search")} onclick={() => surface?.search()} />
          <IconButton icon="save" label={t("editor.save")} onclick={() => active?.save()} />
        </div>
      {/if}
    </div>
  {/if}
  {#if active}
    {#if active.conflict !== undefined}
      <div class="banner" role="status">
        <span>{t(active.conflict ? "editor.changed" : "editor.removed")}</span>
        <Button disabled={active.locked} onclick={() => active?.reload()}>
          {t("editor.reload")}
        </Button>
        <Button
          disabled={active.locked || active.readOnly || !!active.conflict?.read_only}
          onclick={() => active?.keepMine()}
        >
          {t("editor.keep")}
        </Button>
      </div>
    {:else if active.readOnly}
      <div class="banner" role="status">{t("error.read_only")}</div>
    {/if}
    <div class="document">
      {#key active}
        <EditorSurface buffer={active} bind:this={surface} />
      {/key}
    </div>
  {:else}
    <p class="empty">{t("editor.empty")}</p>
  {/if}
</section>

<style>
  .pane {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    background: var(--editor);
  }

  .bar,
  .tabs,
  .tab,
  .actions,
  .banner {
    display: flex;
    align-items: center;
  }

  .bar {
    min-width: 0;
    background: var(--bg);
    border-bottom: 1px solid var(--border);
  }

  .tabs {
    flex: 1;
    overflow-x: auto;
  }

  .tab {
    flex-shrink: 0;
    height: 34px;
    max-width: 210px;
    border-right: 1px solid var(--border);
    border-bottom: 2px solid transparent;
    padding-right: 3px;
  }

  .current {
    border-bottom-color: var(--accent);
    background: var(--editor);
  }

  .file {
    display: flex;
    align-items: center;
    gap: 7px;
    min-width: 0;
    border: 0;
    background: transparent;
    color: var(--text);
    font: inherit;
    height: 100%;
    padding: 0 8px 0 11px;
    cursor: pointer;
  }

  .file span:first-child {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .dot {
    flex: 0 0 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--accent);
  }

  .actions {
    padding: 0 3px;
  }

  .banner {
    flex-wrap: wrap;
    gap: 6px;
    padding: 6px 8px;
    background: var(--panel);
    border-bottom: 1px solid var(--border);
  }

  .banner span {
    flex: 1 1 11rem;
    overflow-wrap: anywhere;
  }

  .document {
    flex: 1;
    min-height: 0;
  }

  .empty {
    margin: auto;
    color: var(--text-muted);
  }
</style>
