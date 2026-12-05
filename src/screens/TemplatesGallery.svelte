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
  let codeOpen = $state<Record<string, boolean>>({});

  function toggleCode(id: string) {
    codeOpen = { ...codeOpen, [id]: !codeOpen[id] };
  }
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
            {#if codeOpen[tpl.id]}
              <pre class="preview"><code>{tpl.preview}</code></pre>
            {:else}
              <div class="sheet-stage" aria-hidden="true">
                <svg
                  class="sheet"
                  class:wide={tpl.id === "beamer" || tpl.id === "poster"}
                  viewBox={tpl.id === "beamer" || tpl.id === "poster"
                    ? "0 0 180 112"
                    : "0 0 120 156"}
                >
                  {#if tpl.id === "beamer"}
                    <rect width="180" height="112" rx="4" fill="#ffffff" />
                    <rect width="180" height="26" rx="4" fill="#2563eb" />
                    <rect x="14" y="9" width="84" height="8" rx="2" fill="#ffffff" />
                    <circle cx="20" cy="46" r="3" fill="#2563eb" />
                    <rect x="30" y="43" width="110" height="5" rx="2" fill="#334155" />
                    <circle cx="20" cy="62" r="3" fill="#2563eb" />
                    <rect x="30" y="59" width="94" height="5" rx="2" fill="#64748b" />
                    <circle cx="20" cy="78" r="3" fill="#2563eb" />
                    <rect x="30" y="75" width="122" height="5" rx="2" fill="#64748b" />
                    <rect x="14" y="96" width="44" height="4" rx="2" fill="#cbd5e1" />
                  {:else if tpl.id === "poster"}
                    <rect width="180" height="112" rx="4" fill="#ffffff" />
                    <rect width="180" height="24" rx="4" fill="#0f766e" />
                    <rect x="30" y="8" width="120" height="8" rx="2" fill="#ffffff" />
                    <rect x="10" y="32" width="48" height="70" rx="3" fill="#f1f5f9" />
                    <rect x="66" y="32" width="48" height="70" rx="3" fill="#f1f5f9" />
                    <rect x="122" y="32" width="48" height="70" rx="3" fill="#f1f5f9" />
                    <rect x="15" y="38" width="34" height="5" rx="2" fill="#0f766e" />
                    <rect x="71" y="38" width="38" height="24" rx="2" fill="#99f6e4" />
                    <rect x="127" y="38" width="34" height="5" rx="2" fill="#0f766e" />
                  {:else if tpl.id === "cvpr"}
                    <rect width="120" height="156" rx="3" fill="#ffffff" />
                    <rect x="16" y="14" width="88" height="8" rx="2" fill="#0f172a" />
                    <rect x="34" y="26" width="52" height="4" rx="2" fill="#64748b" />
                    <rect x="12" y="38" width="44" height="32" rx="2" fill="#e2e8f0" />
                    <rect x="64" y="38" width="44" height="5" rx="1.5" fill="#1e293b" />
                    <rect x="64" y="47" width="44" height="3" rx="1" fill="#94a3b8" />
                    <rect x="64" y="54" width="40" height="3" rx="1" fill="#94a3b8" />
                    <rect x="64" y="61" width="44" height="3" rx="1" fill="#94a3b8" />
                    <rect x="12" y="78" width="44" height="4" rx="1" fill="#94a3b8" />
                    <rect x="12" y="86" width="40" height="4" rx="1" fill="#94a3b8" />
                    <rect x="12" y="94" width="44" height="4" rx="1" fill="#94a3b8" />
                    <rect x="64" y="78" width="44" height="4" rx="1" fill="#94a3b8" />
                    <rect x="64" y="86" width="44" height="24" rx="2" fill="#dbeafe" />
                  {:else if tpl.id === "cv"}
                    <rect width="120" height="156" rx="3" fill="#ffffff" />
                    <rect width="120" height="32" rx="3" fill="#1e293b" />
                    <rect x="14" y="10" width="60" height="7" rx="2" fill="#ffffff" />
                    <rect x="14" y="21" width="42" height="4" rx="1.5" fill="#94a3b8" />
                    <rect x="14" y="42" width="38" height="5" rx="1.5" fill="#2563eb" />
                    <rect x="14" y="52" width="92" height="4" rx="1" fill="#cbd5e1" />
                    <rect x="14" y="60" width="76" height="4" rx="1" fill="#cbd5e1" />
                    <rect x="14" y="74" width="44" height="5" rx="1.5" fill="#2563eb" />
                    <rect x="14" y="84" width="92" height="4" rx="1" fill="#cbd5e1" />
                    <rect x="14" y="92" width="84" height="4" rx="1" fill="#cbd5e1" />
                    <rect x="14" y="106" width="36" height="5" rx="1.5" fill="#2563eb" />
                    <rect x="14" y="116" width="70" height="4" rx="1" fill="#cbd5e1" />
                  {:else if tpl.id === "thesis" || tpl.id === "book"}
                    <rect width="120" height="156" rx="3" fill="#ffffff" />
                    <rect x="20" y="28" width="80" height="2" fill="#334155" />
                    <rect x="18" y="40" width="84" height="9" rx="2" fill="#0f172a" />
                    <rect x="30" y="54" width="60" height="6" rx="2" fill="#475569" />
                    <rect x="20" y="68" width="80" height="2" fill="#334155" />
                    <rect x="38" y="96" width="44" height="5" rx="1.5" fill="#64748b" />
                    <rect x="44" y="128" width="32" height="4" rx="1.5" fill="#94a3b8" />
                  {:else if tpl.id === "letter"}
                    <rect width="120" height="156" rx="3" fill="#ffffff" />
                    <rect x="74" y="14" width="34" height="4" rx="1" fill="#475569" />
                    <rect x="74" y="21" width="28" height="3" rx="1" fill="#94a3b8" />
                    <rect x="14" y="34" width="40" height="4" rx="1" fill="#334155" />
                    <rect x="14" y="48" width="92" height="4" rx="1" fill="#cbd5e1" />
                    <rect x="14" y="56" width="92" height="4" rx="1" fill="#cbd5e1" />
                    <rect x="14" y="64" width="76" height="4" rx="1" fill="#cbd5e1" />
                    <rect x="14" y="78" width="92" height="4" rx="1" fill="#cbd5e1" />
                    <rect x="14" y="86" width="82" height="4" rx="1" fill="#cbd5e1" />
                    <rect x="14" y="110" width="38" height="4" rx="1" fill="#334155" />
                  {:else if tpl.id === "homework"}
                    <rect width="120" height="156" rx="3" fill="#ffffff" />
                    <rect x="14" y="14" width="92" height="12" rx="2" fill="#eef2ff" />
                    <rect x="20" y="18" width="54" height="4" rx="1" fill="#4338ca" />
                    <rect x="14" y="36" width="42" height="5" rx="1.5" fill="#1e293b" />
                    <rect
                      x="14"
                      y="46"
                      width="92"
                      height="18"
                      rx="2"
                      fill="#f8fafc"
                      stroke="#cbd5e1"
                    />
                    <rect x="14" y="74" width="46" height="5" rx="1.5" fill="#1e293b" />
                    <rect
                      x="14"
                      y="84"
                      width="92"
                      height="22"
                      rx="2"
                      fill="#f8fafc"
                      stroke="#cbd5e1"
                    />
                    <rect x="14" y="116" width="76" height="4" rx="1" fill="#94a3b8" />
                  {:else}
                    <rect width="120" height="156" rx="3" fill="#ffffff" />
                    <rect x="22" y="18" width="76" height="8" rx="2" fill="#0f172a" />
                    <rect x="38" y="30" width="44" height="4" rx="1.5" fill="#64748b" />
                    <rect x="14" y="44" width="92" height="1" fill="#e2e8f0" />
                    <rect x="14" y="54" width="46" height="5" rx="1.5" fill="#1e293b" />
                    <rect x="14" y="64" width="92" height="4" rx="1" fill="#cbd5e1" />
                    <rect x="14" y="72" width="92" height="4" rx="1" fill="#cbd5e1" />
                    <rect x="14" y="80" width="72" height="4" rx="1" fill="#cbd5e1" />
                    <rect x="14" y="96" width="52" height="5" rx="1.5" fill="#1e293b" />
                    <rect x="14" y="106" width="92" height="4" rx="1" fill="#cbd5e1" />
                    <rect x="14" y="114" width="84" height="4" rx="1" fill="#cbd5e1" />
                  {/if}
                </svg>
              </div>
            {/if}
            <div class="card-body">
              <div class="card-head">
                <strong>{tpl.name}</strong>
                <Badge>{categoryLabel(tpl.category)}</Badge>
              </div>
              <p class="desc">{tpl.description}</p>
              <div class="card-actions">
                <Button onclick={() => toggleCode(tpl.id)}>
                  {codeOpen[tpl.id] ? t("templates.showPreview") : t("templates.showCode")}
                </Button>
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

  .sheet-stage {
    height: 150px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--bg-subtle);
    border-bottom: 1px solid var(--border);
    padding: 10px;
  }

  .sheet {
    height: 128px;
    width: auto;
    border-radius: 3px;
    box-shadow: 0 3px 10px rgba(15, 23, 42, 0.16);
  }

  .sheet.wide {
    height: 108px;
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
