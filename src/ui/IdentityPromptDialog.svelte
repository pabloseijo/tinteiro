<script lang="ts">
  import { untrack } from "svelte";
  import { t } from "../i18n/index.svelte";
  import { saveProjectIdentity } from "../state/collab.svelte";
  import Button from "./Button.svelte";
  import Dialog from "./Dialog.svelte";

  let {
    initialName,
    onclose,
  }: {
    initialName: string;
    onclose: () => void;
  } = $props();

  let name = $state(untrack(() => initialName));
  let saving = $state(false);

  async function submit() {
    if (!name.trim() || saving) return;
    saving = true;
    const ok = await saveProjectIdentity(name);
    saving = false;
    if (ok) onclose();
  }
</script>

<Dialog title={t("identity.promptTitle")} {onclose}>
  <form
    class="form"
    onsubmit={(e) => {
      e.preventDefault();
      void submit();
    }}
  >
    <p class="muted">{t("identity.promptBody")}</p>
    <label>
      {t("identity.nameLabel")}
      <input bind:value={name} placeholder={t("identity.namePlaceholder")} />
    </label>
  </form>
  {#snippet actions()}
    <Button onclick={onclose}>{t("dialog.cancel")}</Button>
    <Button variant="primary" disabled={saving || !name.trim()} onclick={() => void submit()}>
      {t("identity.save")}
    </Button>
  {/snippet}
</Dialog>

<style>
  .form {
    display: grid;
    gap: 10px;
  }

  .muted {
    margin: 0;
    color: var(--text-muted);
    font-size: 12px;
  }

  label {
    display: grid;
    gap: 4px;
    font-size: 12px;
    color: var(--text-muted);
  }

  input {
    height: 28px;
    padding: 0 8px;
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    background: var(--bg);
    color: var(--text);
    font: inherit;
  }
</style>
