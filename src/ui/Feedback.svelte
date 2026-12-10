<script lang="ts">
  import { t } from "../i18n/index.svelte";
  import { dialog, notice } from "../state/feedback.svelte";
  import { installUpdate, update } from "../state/update.svelte";
  import Button from "./Button.svelte";
  import Dialog from "./Dialog.svelte";

  let name = $state("");

  // A new prompt starts from its own initial text.
  $effect(() => {
    if (dialog.ask?.kind === "prompt") name = dialog.ask.value;
  });

  function answer(result: string | boolean | null) {
    const ask = dialog.ask;
    dialog.ask = null;
    if (ask?.kind === "prompt") ask.resolve(result === true ? name.trim() : null);
    else if (ask?.kind === "confirm") ask.resolve(result === true);
  }
</script>

{#if dialog.ask}
  {@const ask = dialog.ask}
  <Dialog title={ask.title} onclose={() => answer(null)}>
    {#if ask.kind === "prompt"}
      <label>
        {t("dialog.name")}
        <!-- svelte-ignore a11y_autofocus -->
        <input
          bind:value={name}
          autofocus
          spellcheck="false"
          onkeydown={(event) => event.key === "Enter" && answer(true)}
        />
      </label>
    {:else}
      <p>{ask.message}</p>
    {/if}
    {#snippet actions()}
      <Button onclick={() => answer(null)}>{t("dialog.cancel")}</Button>
      <Button variant="primary" onclick={() => answer(true)}>{ask.action}</Button>
    {/snippet}
  </Dialog>
{/if}

{#if update.latest}
  <div class="update">
    <Button variant="primary" disabled={update.installing} onclick={() => void installUpdate()}>
      {update.installing ? t("update.installing") : t("update.install", { version: update.latest })}
    </Button>
  </div>
{/if}

{#if notice.text}
  <div class="notice" role="alert">{notice.text}</div>
{/if}

<style>
  p {
    margin: 0;
  }

  label {
    display: grid;
    gap: 4px;
    color: var(--text-muted);
  }

  input {
    height: 28px;
    padding: 0 8px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--editor);
    color: var(--text);
    font: inherit;
  }

  .update {
    position: fixed;
    left: 16px;
    bottom: 16px;
    z-index: 40;
  }

  .notice {
    position: fixed;
    right: 16px;
    bottom: 16px;
    z-index: 40;
    max-width: 360px;
    padding: 8px 12px;
    border: 1px solid var(--error);
    border-radius: 8px;
    background: var(--editor);
    color: var(--text);
    box-shadow: 0 6px 20px rgb(0 0 0 / 0.18);
  }
</style>
