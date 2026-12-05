<script lang="ts">
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { askGuides, type QaResult } from "../help/qa";
  import { language, t } from "../i18n/index.svelte";
  import { showError } from "../state/feedback.svelte";
  import Button from "./Button.svelte";
  import Dialog from "./Dialog.svelte";

  let { onclose }: { onclose: () => void } = $props();

  const docsBase = "https://pabloseijo.github.io/tinteiro/";
  const discussionsUrl = "https://github.com/pabloseijo/tinteiro/discussions";

  let query = $state("");
  const result = $derived<QaResult | null>(
    query.trim().length > 0 ? askGuides(query, language.current) : null,
  );

  function openSection(urlPath: string): void {
    const locale = language.current;
    const prefix = locale === "en" ? docsBase : `${docsBase}${locale}/`;
    void openUrl(`${prefix}${urlPath}`).catch(() => showError(new Error(t("help.openFailed"))));
  }

  function openSupport(): void {
    void openUrl(discussionsUrl).catch(() => showError(new Error(t("help.openFailed"))));
  }
</script>

<Dialog title={t("qa.title")} {onclose}>
  <div class="qa">
    <p class="muted">{t("qa.intro")}</p>
    <input
      class="query"
      type="search"
      bind:value={query}
      placeholder={t("qa.placeholder")}
      aria-label={t("qa.title")}
    />

    {#if result}
      {#if result.covered}
        <div class="hits">
          {#each result.hits as hit (hit.section.id)}
            <article class="hit">
              <div class="hit-head">
                <strong>{hit.section.heading}</strong>
                <span class="page">{hit.section.pageTitle}</span>
              </div>
              <p class="excerpt">{hit.section.excerpt}</p>
              <div class="hit-actions">
                <Button onclick={() => openSection(hit.urlPath)}>{t("qa.openSection")}</Button>
              </div>
            </article>
          {/each}
        </div>
      {:else}
        <div class="abstain">
          <p>{t("qa.notCovered")}</p>
          <Button onclick={openSupport}>{t("qa.openSupport")}</Button>
        </div>
      {/if}
    {/if}
  </div>

  {#snippet actions()}
    <Button variant="primary" onclick={onclose}>{t("cm.close")}</Button>
  {/snippet}
</Dialog>

<style>
  .qa {
    display: grid;
    gap: 10px;
    min-width: 340px;
  }

  .muted {
    margin: 0;
    color: var(--text-muted);
    font-size: 12px;
  }

  .query {
    height: 32px;
    padding: 0 10px;
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    background: var(--bg);
    color: var(--text);
    font: inherit;
  }

  .hits {
    display: grid;
    gap: 8px;
    max-height: 320px;
    overflow: auto;
  }

  .hit {
    display: grid;
    gap: 6px;
    padding: 8px 10px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--panel);
  }

  .hit-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 8px;
    font-size: 13px;
  }

  .page {
    color: var(--text-muted);
    font-size: 11px;
  }

  .excerpt {
    margin: 0;
    font-size: 12px;
    line-height: 1.45;
    color: var(--text);
  }

  .hit-actions {
    display: flex;
    justify-content: flex-end;
  }

  .abstain {
    display: grid;
    gap: 8px;
    padding: 10px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--panel);
    font-size: 12px;
  }

  .abstain p {
    margin: 0;
    color: var(--text-muted);
  }
</style>
