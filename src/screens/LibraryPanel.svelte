<script lang="ts">
  import { open, save } from "@tauri-apps/plugin-dialog";
  import { t } from "../i18n/index.svelte";
  import type { LibraryReference } from "../ipc/bindings/LibraryReference";
  import type { LibraryState } from "../ipc/bindings/LibraryState";
  import {
    libraryAddBibtex,
    libraryEnsureProjectEntry,
    libraryExportBibtex,
    libraryFetchDoi,
    libraryImportBibtex,
    libraryList,
    libraryRefreshZotero,
    libraryRemove,
    librarySetZoteroPath,
  } from "../ipc/library";
  import { showError } from "../state/feedback.svelte";
  import Badge from "../ui/Badge.svelte";
  import Button from "../ui/Button.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import IconButton from "../ui/IconButton.svelte";

  let {
    projectId = null,
    oncite,
    onchanged,
  }: {
    projectId?: string | null;
    oncite?: (key: string) => void;
    onchanged?: () => void;
  } = $props();

  let library = $state<LibraryState>({ references: [], zotero_export_path: null });
  let query = $state("");
  let addOpen = $state(false);
  let bibtexDraft = $state("");
  let doiDraft = $state("");
  let fetchingDoi = $state(false);
  let settingsOpen = $state(false);

  async function fetchFromDoi(): Promise<void> {
    if (!doiDraft.trim() || fetchingDoi) return;
    fetchingDoi = true;
    try {
      const fetched = await libraryFetchDoi(doiDraft);
      bibtexDraft = bibtexDraft.trim() ? `${bibtexDraft.trim()}\n\n${fetched}` : fetched;
      doiDraft = "";
    } catch (error) {
      showError(error);
    } finally {
      fetchingDoi = false;
    }
  }
  let zoteroDraft = $state("");

  async function load(): Promise<void> {
    try {
      library = await libraryList();
    } catch (error) {
      showError(error);
    }
  }

  $effect(() => {
    void load();
  });

  const filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    if (!q) return library.references;
    return library.references.filter((ref) =>
      `${ref.key} ${ref.author} ${ref.year} ${ref.title}`.toLowerCase().includes(q),
    );
  });

  async function submitBibtex(): Promise<void> {
    if (!bibtexDraft.trim()) return;
    try {
      await libraryAddBibtex(bibtexDraft);
      bibtexDraft = "";
      addOpen = false;
      await load();
      onchanged?.();
    } catch (error) {
      showError(error);
    }
  }

  async function importBib(): Promise<void> {
    try {
      const picked = await open({
        filters: [{ name: "BibTeX", extensions: ["bib"] }],
      });
      if (!picked || Array.isArray(picked)) return;
      await libraryImportBibtex(picked);
      await load();
      onchanged?.();
    } catch (error) {
      showError(error);
    }
  }

  async function exportBib(): Promise<void> {
    try {
      const dest = await save({
        defaultPath: "library.bib",
        filters: [{ name: "BibTeX", extensions: ["bib"] }],
      });
      if (dest) await libraryExportBibtex(dest);
    } catch (error) {
      showError(error);
    }
  }

  async function refreshZotero(): Promise<void> {
    if (!library.zotero_export_path) {
      zoteroDraft = "";
      settingsOpen = true;
      return;
    }
    try {
      library = await libraryRefreshZotero();
      onchanged?.();
    } catch (error) {
      showError(error);
    }
  }

  function openSettings(): void {
    zoteroDraft = library.zotero_export_path ?? "";
    settingsOpen = true;
  }

  async function chooseZoteroFile(): Promise<void> {
    const picked = await open({
      filters: [{ name: "BibTeX", extensions: ["bib"] }],
    });
    if (picked && !Array.isArray(picked)) zoteroDraft = picked;
  }

  async function saveSettings(): Promise<void> {
    try {
      library = await librarySetZoteroPath(zoteroDraft.trim() || null);
      settingsOpen = false;
    } catch (error) {
      showError(error);
    }
  }

  async function removeItem(item: LibraryReference): Promise<void> {
    try {
      await libraryRemove(item.id);
      await load();
      onchanged?.();
    } catch (error) {
      showError(error);
    }
  }

  async function citeItem(item: LibraryReference): Promise<void> {
    if (!projectId) return;
    try {
      const key = await libraryEnsureProjectEntry(projectId, "references.bib", item.id);
      oncite?.(key);
    } catch (error) {
      showError(error);
    }
  }
</script>

<section class="library" aria-label={t("library.title")}>
  <div class="bar">
    <input
      type="search"
      bind:value={query}
      placeholder={t("library.search")}
      aria-label={t("library.search")}
    />
    <div class="bar-actions">
      <Button onclick={() => (addOpen = true)}>{t("library.add")}</Button>
      <Button onclick={() => void importBib()}>{t("library.import")}</Button>
      <Button onclick={() => void exportBib()} disabled={library.references.length === 0}>
        {t("library.export")}
      </Button>
      <IconButton
        icon="refresh"
        label={t("library.refresh")}
        onclick={() => void refreshZotero()}
      />
      <IconButton icon="settings" label={t("library.settings")} onclick={openSettings} />
    </div>
  </div>

  {#if filtered.length === 0}
    <p class="empty">{t("library.empty")}</p>
  {:else}
    <ul class="items">
      {#each filtered as item (item.id)}
        <li>
          <div class="meta">
            <div class="headline">
              <strong>{item.title || item.key}</strong>
              <Badge>{item.key}</Badge>
              {#if item.year}<span class="muted">{item.year}</span>{/if}
            </div>
            {#if item.author}
              <span class="muted">{item.author}</span>
            {/if}
          </div>
          <div class="item-actions">
            {#if projectId && oncite}
              <Button variant="primary" onclick={() => void citeItem(item)}>
                {t("library.cite")}
              </Button>
            {/if}
            <IconButton
              icon="trash"
              label={t("library.remove")}
              onclick={() => void removeItem(item)}
            />
          </div>
        </li>
      {/each}
    </ul>
  {/if}
</section>

{#if addOpen}
  <Dialog title={t("library.addTitle")} onclose={() => (addOpen = false)}>
    <div class="doi-row">
      <input
        bind:value={doiDraft}
        placeholder={t("library.doiPlaceholder")}
        aria-label={t("library.fetchDoi")}
        onkeydown={(e) => {
          if (e.key === "Enter") void fetchFromDoi();
        }}
      />
      <Button disabled={!doiDraft.trim() || fetchingDoi} onclick={() => void fetchFromDoi()}>
        {fetchingDoi ? t("library.fetchingDoi") : t("library.fetchDoi")}
      </Button>
    </div>
    <textarea
      rows="7"
      bind:value={bibtexDraft}
      placeholder={t("library.bibtexPlaceholder")}
      aria-label={t("library.addTitle")}></textarea>
    {#snippet actions()}
      <Button onclick={() => (addOpen = false)}>{t("dialog.cancel")}</Button>
      <Button variant="primary" disabled={!bibtexDraft.trim()} onclick={() => void submitBibtex()}>
        {t("library.add")}
      </Button>
    {/snippet}
  </Dialog>
{/if}

{#if settingsOpen}
  <Dialog title={t("library.settingsTitle")} onclose={() => (settingsOpen = false)}>
    <div class="settings-form">
      <p class="muted">{t("library.zoteroHint")}</p>
      <div class="loc">
        <input
          bind:value={zoteroDraft}
          placeholder={t("library.zoteroPlaceholder")}
          aria-label={t("library.zoteroLabel")}
        />
        <Button onclick={() => void chooseZoteroFile()}>{t("projects.browse")}</Button>
      </div>
    </div>
    {#snippet actions()}
      <Button onclick={() => (settingsOpen = false)}>{t("dialog.cancel")}</Button>
      <Button variant="primary" onclick={() => void saveSettings()}>{t("history.save")}</Button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .library {
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-height: 0;
    height: 100%;
    padding: 8px;
  }

  .bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }

  .bar input[type="search"] {
    flex: 1;
    min-width: 140px;
    height: 30px;
    padding: 0 8px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--editor);
    color: var(--text);
    font: inherit;
  }

  .bar-actions {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 4px;
  }

  .items {
    list-style: none;
    margin: 0;
    padding: 0;
    overflow: auto;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .items li {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 8px;
    padding: 8px 10px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--panel);
  }

  .meta {
    display: grid;
    gap: 3px;
    min-width: 0;
  }

  .headline {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
    font-size: 13px;
  }

  .muted {
    color: var(--text-muted);
    font-size: 12px;
  }

  .item-actions {
    display: flex;
    align-items: center;
    gap: 4px;
    flex-shrink: 0;
  }

  .empty {
    margin: 24px auto;
    color: var(--text-muted);
    font-size: 13px;
    text-align: center;
  }

  textarea {
    width: 100%;
    padding: 8px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--bg);
    color: var(--text);
    font-family: var(--mono);
    font-size: 12px;
    resize: vertical;
  }

  .settings-form {
    display: grid;
    gap: 8px;
  }

  .loc {
    display: flex;
    gap: 6px;
  }

  .loc input {
    flex: 1;
    height: 28px;
    padding: 0 8px;
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    background: var(--bg);
    color: var(--text);
    font: inherit;
  }
  .doi-row {
    display: flex;
    gap: 8px;
    margin-bottom: 10px;
  }

  .doi-row input {
    flex: 1;
    min-width: 0;
    height: 30px;
    padding: 0 8px;
    border: 1px solid var(--border);
    border-radius: 5px;
    background: var(--editor);
    color: var(--text);
    font: inherit;
    font-size: 13px;
  }
</style>
