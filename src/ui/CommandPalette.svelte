<script lang="ts">
  import { commands, formatShortcut, shortcutFromEvent, type Command } from "../commands/registry";
  import { t } from "../i18n/index.svelte";
  import Button from "./Button.svelte";

  let { onclose }: { onclose: () => void } = $props();

  let dialog = $state<HTMLDialogElement>();
  let searchInput = $state<HTMLInputElement>();
  let query = $state("");
  let selected = $state(0);
  let recordingId = $state<string | null>(null);
  let conflictMessage = $state<string | null>(null);
  let revision = $state(0);

  $effect(() => commands.subscribe(() => revision++));

  $effect(() => {
    dialog?.showModal();
    searchInput?.focus();
  });

  const allCommands = $derived.by(() => {
    void revision;
    return commands.list(true);
  });

  const filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    if (!q) return allCommands;
    return allCommands.filter((cmd) => {
      const title = t(cmd.titleKey).toLowerCase();
      const shortcut = formatShortcut(commands.keysFor(cmd.id)).toLowerCase();
      return title.includes(q) || shortcut.includes(q);
    });
  });

  const hasAnyOverride = $derived.by(() => {
    void revision;
    return allCommands.some((cmd) => commands.hasOverride(cmd.id));
  });

  $effect(() => {
    if (selected >= filtered.length) selected = Math.max(0, filtered.length - 1);
  });

  function runCommand(cmd: Command): void {
    onclose();
    void cmd.run();
  }

  function startRecording(id: string): void {
    recordingId = id;
    conflictMessage = null;
  }

  function resetCommand(id: string): void {
    conflictMessage = null;
    const result = commands.reset(id);
    if (!result.ok) {
      conflictMessage = t("palette.conflict", { command: t(result.conflict.titleKey) });
    }
  }

  function onDialogKeydown(event: KeyboardEvent): void {
    if (recordingId) {
      event.preventDefault();
      event.stopPropagation();
      if (event.key === "Escape") {
        recordingId = null;
        conflictMessage = null;
        return;
      }
      if (event.key === "Backspace" && !event.ctrlKey && !event.metaKey && !event.altKey) {
        commands.rebind(recordingId, null);
        recordingId = null;
        conflictMessage = null;
        return;
      }
      const pressed = shortcutFromEvent(event);
      if (!pressed) return;
      const result = commands.rebind(recordingId, pressed);
      if (result.ok) {
        recordingId = null;
        conflictMessage = null;
      } else if (result.conflict) {
        conflictMessage = t("palette.conflict", { command: t(result.conflict.titleKey) });
      }
      return;
    }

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
      runCommand(current);
    }
  }
</script>

<dialog bind:this={dialog} {onclose} onkeydown={onDialogKeydown} aria-label={t("palette.title")}>
  <div class="header">
    <input
      bind:this={searchInput}
      type="search"
      bind:value={query}
      placeholder={t("palette.placeholder")}
      aria-label={t("palette.placeholder")}
    />
  </div>

  {#if conflictMessage}
    <p class="conflict" role="alert">{conflictMessage}</p>
  {/if}

  <ul class="list" role="listbox">
    {#each filtered as cmd, index (cmd.id)}
      {@const keys = commands.keysFor(cmd.id)}
      {@const isRecording = recordingId === cmd.id}
      <li class:selected={index === selected}>
        <button
          type="button"
          class="run"
          onclick={() => runCommand(cmd)}
          onmouseenter={() => (selected = index)}
        >
          <span class="title">{t(cmd.titleKey)}</span>
          {#if isRecording}
            <span class="recording">{t("palette.pressKeys")}</span>
          {:else if keys}
            <kbd>{formatShortcut(keys)}</kbd>
          {/if}
        </button>
        <div class="row-actions">
          <button
            type="button"
            class="mini"
            onclick={() => (isRecording ? (recordingId = null) : startRecording(cmd.id))}
          >
            {isRecording ? t("dialog.cancel") : t("palette.rebind")}
          </button>
          {#if commands.hasOverride(cmd.id)}
            <button type="button" class="mini" onclick={() => resetCommand(cmd.id)}>
              {t("palette.reset")}
            </button>
          {/if}
        </div>
      </li>
    {:else}
      <li class="empty">{t("palette.empty")}</li>
    {/each}
  </ul>

  <div class="footer">
    {#if hasAnyOverride}
      <Button
        onclick={() => {
          conflictMessage = null;
          commands.resetAll();
        }}
      >
        {t("palette.resetAll")}
      </Button>
    {:else}
      <span></span>
    {/if}
    <Button onclick={onclose}>{t("cm.close")}</Button>
  </div>
</dialog>

<style>
  dialog {
    width: min(560px, 92vw);
    max-height: 75vh;
    padding: 14px;
    border: 1px solid var(--border-strong);
    border-radius: 10px;
    background: var(--editor);
    color: var(--text);
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 0.4);
  }

  .header input {
    width: 100%;
    padding: 8px 10px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--bg);
    color: var(--text);
    font-size: 13px;
  }

  .conflict {
    margin: 8px 0 0;
    padding: 6px 8px;
    border-radius: 6px;
    background: var(--bg);
    color: var(--danger);
    font-size: 12px;
  }

  .list {
    list-style: none;
    margin: 10px 0 0;
    padding: 0;
    max-height: 48vh;
    overflow: auto;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  li {
    display: flex;
    align-items: center;
    gap: 6px;
    border-radius: 6px;
  }

  li.selected {
    background: var(--accent-soft);
  }

  .run {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 7px 10px;
    border: 0;
    background: transparent;
    color: var(--text);
    text-align: left;
    font-size: 13px;
    cursor: pointer;
  }

  kbd {
    padding: 2px 6px;
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    background: var(--bg);
    font-family: var(--mono);
    font-size: 11px;
    color: var(--text-muted);
  }

  .recording {
    font-size: 11px;
    color: var(--accent);
    font-weight: 600;
  }

  .row-actions {
    display: flex;
    gap: 4px;
    padding-right: 6px;
  }

  .mini {
    padding: 2px 6px;
    border: 1px solid var(--border);
    border-radius: 4px;
    background: var(--bg);
    color: var(--text-muted);
    font-size: 11px;
    cursor: pointer;
  }

  .mini:hover {
    color: var(--text);
    border-color: var(--border-strong);
  }

  .empty {
    padding: 14px;
    justify-content: center;
    color: var(--text-muted);
    font-size: 13px;
  }

  .footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin-top: 12px;
  }
</style>
