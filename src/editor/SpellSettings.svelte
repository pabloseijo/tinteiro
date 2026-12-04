<script lang="ts">
  import { open as pickFile } from "@tauri-apps/plugin-dialog";
  import { errorText, t } from "../i18n/index.svelte";
  import type { SpellLanguage } from "../ipc/bindings/SpellLanguage";
  import { importSpelling, selectSpelling, spell, spellLanguages } from "../state/spelling.svelte";
  import Button from "../ui/Button.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import IconButton from "../ui/IconButton.svelte";

  let open = $state(false);
  let busy = $state(false);
  let error = $state("");
  const close = () => {
    open = false;
    error = "";
  };

  async function importDictionary(): Promise<void> {
    const language = spell.language;
    if (!language || busy) return;
    busy = true;
    error = "";
    try {
      const path = await pickFile({
        title: t("spell.import"),
        filters: [{ name: "Hunspell", extensions: ["aff"] }],
      });
      if (path) await importSpelling(language, path);
    } catch (failure) {
      error = errorText(failure);
    } finally {
      busy = false;
    }
  }
</script>

<IconButton
  icon="spelling"
  label={t("spell.title")}
  active={spell.available}
  onclick={() => (open = true)}
/>
{#if open}
  <Dialog title={t("spell.title")} onclose={close}>
    <label>
      {t("spell.language")}
      <select
        value={spell.language}
        disabled={busy}
        onchange={(event) => {
          error = "";
          selectSpelling(event.currentTarget.value as SpellLanguage | "");
        }}
      >
        <option value="">{t("spell.off")}</option>
        {#each spellLanguages as language (language)}
          <option value={language}>{t(`spell.${language}`)}</option>
        {/each}
      </select>
    </label>
    {#if spell.language}
      <p>{t(spell.available ? "spell.installed" : "spell.importHint")}</p>
    {/if}
    {#if error}<p role="alert">{error}</p>{/if}
    {#snippet actions()}
      {#if spell.language}<Button disabled={busy} onclick={importDictionary}>
          {t("spell.import")}
        </Button>{/if}
      <Button onclick={close}>{t("cm.close")}</Button>
    {/snippet}
  </Dialog>
{/if}

<style>
  label {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  select {
    color: var(--text);
    background: var(--editor);
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    padding: 4px;
    font: inherit;
  }
  p {
    color: var(--text-muted);
  }
</style>
