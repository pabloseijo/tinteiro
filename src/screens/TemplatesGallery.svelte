<script lang="ts">
  import { open } from "@tauri-apps/plugin-dialog";
  import { onMount } from "svelte";
  import { t } from "../i18n/index.svelte";
  import type { TemplateInfo } from "../ipc/bindings/TemplateInfo";
  import { createFromTemplate, importTemplate, listTemplates } from "../ipc/projects";
  import { promptText, showError } from "../state/feedback.svelte";
  import { refreshProjects } from "../state/projects.svelte";
  import { openProject } from "../state/session.svelte";
  import Badge from "../ui/Badge.svelte";
  import Button from "../ui/Button.svelte";

  const CATEGORIES = [
    { id: "articles", accent: "#f38ba8" },
    { id: "theses", accent: "#a6e3a1" },
    { id: "presentations", accent: "#89b4fa" },
    { id: "cv", accent: "#f9e2af" },
    { id: "homework", accent: "#cba6f7" },
    { id: "custom", accent: "#94e2d5" },
  ] as const;

  type CategoryId = (typeof CATEGORIES)[number]["id"];

  let templates = $state<TemplateInfo[]>([]);
  let loading = $state(true);
  let creating = $state<string | null>(null);
  let query = $state("");
  let activeCategory = $state<CategoryId | null>(null);

  function categoryLabel(id: string): string {
    switch (id) {
      case "articles":
        return t("templates.cat.articles");
      case "theses":
        return t("templates.cat.theses");
      case "presentations":
        return t("templates.cat.presentations");
      case "cv":
        return t("templates.cat.cv");
      case "homework":
        return t("templates.cat.homework");
      default:
        return t("templates.cat.custom");
    }
  }

  const filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return templates.filter((item) => {
      if (activeCategory && item.category !== activeCategory) return false;
      if (!q) return true;
      return (
        item.name.toLowerCase().includes(q) ||
        item.description.toLowerCase().includes(q) ||
        item.category.toLowerCase().includes(q)
      );
    });
  });

  async function load(): Promise<void> {
    loading = true;
    try {
      templates = await listTemplates();
    } catch (error) {
      showError(error);
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    void load();
  });

  async function useTemplate(tpl: TemplateInfo): Promise<void> {
    if (creating) return;
    try {
      const parent = await open({ directory: true });
      if (!parent || Array.isArray(parent)) return;
      const folderName = await promptText(
        t("templates.folderNamePrompt", { name: tpl.name }),
        t("templates.use"),
        tpl.id.replace(/^(user|policy:\d+):/, ""),
      );
      if (!folderName?.trim()) return;
      creating = tpl.id;
      const sep = parent.includes("\\") ? "\\" : "/";
      const dest = `${parent.replace(/[\\/]+$/, "")}${sep}${folderName.trim()}`;
      const snapshot = await createFromTemplate(tpl.id, dest);
      await refreshProjects();
      await openProject(snapshot.root);
    } catch (error) {
      showError(error);
    } finally {
      creating = null;
    }
  }

  async function importFolder(): Promise<void> {
    try {
      const folder = await open({ directory: true });
      if (!folder || Array.isArray(folder)) return;
      const fallback = folder.split(/[\\/]/).filter(Boolean).pop() ?? "template";
      const name = await promptText(t("templates.importLocal"), t("dialog.create"), fallback);
      if (!name?.trim()) return;
      await importTemplate(folder, name.trim());
      await load();
      activeCategory = "custom";
    } catch (error) {
      showError(error);
    }
  }
</script>

<div class="gallery">
  <section class="hero">
    <p class="eyebrow">{"{tinteiro template gallery}"}</p>
    <h1>{t("templates.galleryTitle")}</h1>
    <p class="subtitle">{t("templates.gallerySubtitle")}</p>
    <div class="search-bar">
      <input
        type="search"
        bind:value={query}
        placeholder={t("templates.searchPlaceholder")}
        aria-label={t("templates.galleryTitle")}
      />
      <Button onclick={() => void importFolder()}>{t("templates.importLocal")}</Button>
    </div>
  </section>

  <section class="section">
    <div class="section-head">
      <h2>{t("templates.categories")}</h2>
      {#if activeCategory}
        <Button onclick={() => (activeCategory = null)}>{t("templates.showAll")}</Button>
      {/if}
    </div>
    <div class="categories">
      {#each CATEGORIES as cat (cat.id)}
        <button
          type="button"
          class="cat-card"
          class:active={activeCategory === cat.id}
          onclick={() => (activeCategory = activeCategory === cat.id ? null : cat.id)}
        >
          <div class="cat-art" style:--cat-bg={cat.accent}>
            <svg viewBox="0 0 180 96" aria-hidden="true">
              {#if cat.id === "articles"}
                <rect x="44" y="14" width="92" height="10" rx="4" fill="#fff" opacity="0.9" />
                <rect x="26" y="34" width="60" height="46" rx="6" fill="#fff" opacity="0.75" />
                <rect x="94" y="34" width="60" height="22" rx="6" fill="#fff" opacity="0.55" />
                <rect x="94" y="62" width="60" height="18" rx="6" fill="#fff" opacity="0.8" />
              {:else if cat.id === "theses"}
                <rect x="34" y="18" width="22" height="62" rx="4" fill="#fff" opacity="0.9" />
                <rect x="62" y="12" width="24" height="68" rx="4" fill="#fff" opacity="0.7" />
                <rect x="92" y="22" width="22" height="58" rx="4" fill="#fff" opacity="0.85" />
                <rect x="120" y="16" width="26" height="64" rx="4" fill="#fff" opacity="0.6" />
              {:else if cat.id === "presentations"}
                <rect x="24" y="16" width="132" height="64" rx="8" fill="#fff" opacity="0.85" />
                <rect x="36" y="28" width="70" height="10" rx="4" fill="var(--cat-bg)" />
                <rect
                  x="36"
                  y="46"
                  width="104"
                  height="6"
                  rx="3"
                  fill="var(--cat-bg)"
                  opacity="0.5"
                />
                <rect
                  x="36"
                  y="58"
                  width="84"
                  height="6"
                  rx="3"
                  fill="var(--cat-bg)"
                  opacity="0.5"
                />
              {:else if cat.id === "cv"}
                <circle cx="54" cy="36" r="14" fill="#fff" opacity="0.9" />
                <rect x="78" y="24" width="68" height="10" rx="4" fill="#fff" opacity="0.9" />
                <rect x="78" y="40" width="52" height="7" rx="3" fill="#fff" opacity="0.65" />
                <rect x="40" y="60" width="106" height="8" rx="4" fill="#fff" opacity="0.75" />
                <rect x="40" y="74" width="82" height="7" rx="3" fill="#fff" opacity="0.55" />
              {:else if cat.id === "homework"}
                <rect x="32" y="16" width="116" height="14" rx="4" fill="#fff" opacity="0.9" />
                <rect x="32" y="38" width="90" height="10" rx="4" fill="#fff" opacity="0.75" />
                <rect x="32" y="54" width="108" height="10" rx="4" fill="#fff" opacity="0.6" />
                <rect x="32" y="70" width="76" height="10" rx="4" fill="#fff" opacity="0.8" />
              {:else}
                <rect x="36" y="24" width="108" height="52" rx="8" fill="#fff" opacity="0.85" />
                <rect x="84" y="34" width="12" height="32" rx="4" fill="var(--cat-bg)" />
                <rect x="74" y="44" width="32" height="12" rx="4" fill="var(--cat-bg)" />
              {/if}
            </svg>
          </div>
          <div class="cat-body">
            <strong>{t(`templates.cat.${cat.id}`)}</strong>
            <span>{t(`templates.catDesc.${cat.id}`)}</span>
          </div>
        </button>
      {/each}
    </div>
  </section>

  <section class="section">
    <div class="section-head">
      <h2>
        {activeCategory ? categoryLabel(activeCategory) : t("templates.allTemplates")}
        ({filtered.length})
      </h2>
    </div>
    {#if loading}
      <p class="muted">{t("history.loading")}</p>
    {:else if filtered.length === 0}
      <p class="muted">{t("templates.empty")}</p>
    {:else}
      <div class="grid">
        {#each filtered as tpl (tpl.id)}
          <article class="card">
            <pre class="preview"><code>{tpl.preview}</code></pre>
            <div class="card-body">
              <div class="card-head">
                <strong>{tpl.name}</strong>
                <Badge>{categoryLabel(tpl.category)}</Badge>
              </div>
              <p class="desc">{tpl.description}</p>
              <div class="card-actions">
                <Button
                  variant="primary"
                  disabled={creating !== null}
                  onclick={() => void useTemplate(tpl)}
                >
                  {creating === tpl.id ? t("share.syncing") : t("templates.use")}
                </Button>
              </div>
            </div>
          </article>
        {/each}
      </div>
    {/if}
  </section>
</div>

<style>
  .gallery {
    display: grid;
    gap: 24px;
    padding: 20px 24px 36px;
    overflow: auto;
    height: 100%;
    align-content: start;
  }

  .hero {
    display: grid;
    justify-items: center;
    text-align: center;
    gap: 8px;
    padding: 12px 0 4px;
  }

  .eyebrow {
    margin: 0;
    font-family: "JetBrains Mono", ui-monospace, monospace;
    font-size: 12px;
    color: var(--text-muted);
  }

  .hero h1 {
    margin: 0;
    font-size: 28px;
    font-weight: 700;
  }

  .subtitle {
    margin: 0;
    color: var(--text-muted);
    font-size: 14px;
    max-width: 560px;
  }

  .search-bar {
    display: flex;
    gap: 8px;
    width: 100%;
    max-width: 560px;
    margin-top: 8px;
  }

  .search-bar input {
    flex: 1;
    height: 34px;
    padding: 0 12px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--editor);
    color: var(--text);
    font: inherit;
  }

  .section {
    display: grid;
    gap: 12px;
  }

  .section-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .section-head h2 {
    margin: 0;
    font-size: 18px;
  }

  .categories {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
    gap: 12px;
  }

  .cat-card {
    display: grid;
    text-align: left;
    padding: 0;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--editor);
    color: var(--text);
    overflow: hidden;
    cursor: pointer;
    font: inherit;
  }

  .cat-card.active {
    border-color: var(--accent);
    box-shadow: 0 0 0 2px var(--accent-soft);
  }

  .cat-art {
    height: 92px;
    background: var(--cat-bg);
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .cat-art svg {
    width: 100%;
    height: 100%;
  }

  .cat-body {
    display: grid;
    gap: 4px;
    padding: 10px 12px;
  }

  .cat-body span {
    font-size: 12px;
    color: var(--text-muted);
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    gap: 14px;
  }

  .card {
    display: flex;
    flex-direction: column;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--editor);
    overflow: hidden;
  }

  .preview {
    margin: 0;
    padding: 10px 12px;
    height: 112px;
    overflow: hidden;
    background: var(--panel);
    border-bottom: 1px solid var(--border);
    font-family: "JetBrains Mono", ui-monospace, monospace;
    font-size: 11px;
    line-height: 1.4;
    color: var(--text-muted);
  }

  .card-body {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px;
    flex: 1;
  }

  .card-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .desc {
    margin: 0;
    font-size: 12px;
    color: var(--text-muted);
    flex: 1;
  }

  .card-actions {
    display: flex;
    justify-content: flex-end;
  }

  .muted {
    margin: 0;
    color: var(--text-muted);
    font-size: 13px;
  }
</style>
