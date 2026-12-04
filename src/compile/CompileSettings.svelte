<script lang="ts">
  import { t } from "../i18n/index.svelte";
  import { compileEngines, compileSettings, recompile } from "../state/compile.svelte";
  import Button from "../ui/Button.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import IconButton from "../ui/IconButton.svelte";

  let open = $state(false);
  const close = () => (open = false);
</script>

<IconButton icon="settings" label={t("compile.settings")} onclick={() => (open = true)} />
{#if open}
  <Dialog title={t("compile.settings")} onclose={close}>
    <div class="settings">
      <label class="engine">
        {t("compile.engine")}
        <select bind:value={compileSettings.engine}>
          {#each compileEngines as engine (engine)}
            <option value={engine}>{t(`compile.${engine}`)}</option>
          {/each}
        </select>
      </label>
      <label>
        <input type="checkbox" bind:checked={compileSettings.draft} />{t("compile.draft")}
      </label>
      <label>
        <input type="checkbox" bind:checked={compileSettings.halt} />{t("compile.halt")}
      </label>
      <label>
        <input type="checkbox" bind:checked={compileSettings.auto} />{t("compile.auto")}
      </label>
    </div>
    {#snippet actions()}
      <Button
        onclick={() => {
          close();
          void recompile(true);
        }}
      >
        {t("compile.scratch")}
      </Button>
      <Button onclick={close}>{t("cm.close")}</Button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .settings {
    display: grid;
    gap: 12px;
  }
  label {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .engine {
    justify-content: space-between;
  }
  select {
    color: var(--text);
    background: var(--editor);
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    padding: 4px;
    font: inherit;
  }
</style>
