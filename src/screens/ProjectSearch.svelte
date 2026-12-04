<script lang="ts">
  import { tick } from "svelte";
  import { errorText, t } from "../i18n/index.svelte";
  import type { SearchPreview } from "../ipc/bindings/SearchPreview";
  import { applyProjectSearch, previewProjectSearch } from "../ipc/files";
  import { editProjectFiles, openSource } from "../state/editor.svelte";
  import { reloadTree, session } from "../state/session.svelte";
  import Button from "../ui/Button.svelte";

  let { project, visible }: { project: string; visible: boolean } = $props();
  let query = $state("");
  let replacement = $state("");
  let replace = $state(false);
  let regex = $state(false);
  let matchCase = $state(false);
  let wholeWord = $state(false);
  let preview = $state.raw<SearchPreview>();
  let busy = $state(false);
  let undo = $state(false);
  let status = $state("");
  let error = $state("");
  let input: HTMLInputElement;

  export function focus(): void {
    input?.focus();
    input?.select();
  }

  $effect(() => {
    if (visible) void tick().then(focus);
  });

  function invalidate(): void {
    preview = undefined;
    status = "";
    error = "";
  }

  function report(failure: unknown): void {
    const detail = (failure as { detail?: string } | null)?.detail;
    error = [errorText(failure), detail].filter(Boolean).join(" ");
  }

  async function search(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (!query || busy) return;
    invalidate();
    busy = true;
    try {
      preview = await previewProjectSearch(project, {
        query,
        replacement: replace ? replacement : null,
        regex,
        case_sensitive: matchCase,
        whole_word: wholeWord,
      });
    } catch (failure) {
      report(failure);
    } finally {
      busy = false;
    }
  }

  async function apply(restore: boolean): Promise<void> {
    const id = restore ? null : preview?.id;
    if (busy || id === undefined) return;
    busy = true;
    error = "";
    status = "";
    try {
      const files = await editProjectFiles(project, (protectedFiles) =>
        applyProjectSearch(project, id, protectedFiles),
      );
      undo = !restore && files.length > 0;
      status = t(restore ? "projectSearch.restored" : "projectSearch.applied", {
        count: files.length,
      });
      preview = undefined;
    } catch (failure) {
      const key = (failure as { message_key?: string } | null)?.message_key;
      if (key === "projectSearch.partial") undo = true;
      if (key === "projectSearch.partial" || key === "projectSearch.stale") preview = undefined;
      report(failure);
    } finally {
      if (session.project?.id === project) await reloadTree();
      busy = false;
    }
  }
</script>

<section class="search" aria-label={t("projectSearch.title")}>
  <h2>{t("projectSearch.title")}</h2>
  <form onsubmit={search}>
    <label class="field">
      {t("projectSearch.query")}
      <input bind:this={input} bind:value={query} oninput={invalidate} disabled={busy} />
    </label>
    <div class="options">
      <label>
        <input type="checkbox" bind:checked={regex} onchange={invalidate} disabled={busy} />{t(
          "cm.regexp",
        )}
      </label>
      <label>
        <input type="checkbox" bind:checked={matchCase} onchange={invalidate} disabled={busy} />{t(
          "cm.matchCase",
        )}
      </label>
      <label>
        <input type="checkbox" bind:checked={wholeWord} onchange={invalidate} disabled={busy} />{t(
          "cm.byWord",
        )}
      </label>
      <label>
        <input type="checkbox" bind:checked={replace} onchange={invalidate} disabled={busy} />{t(
          "cm.replaceInput",
        )}
      </label>
    </div>
    {#if replace}
      <label class="field">
        {t("projectSearch.replacement")}
        <input bind:value={replacement} oninput={invalidate} disabled={busy} />
      </label>
    {/if}
    <div class="actions">
      <button class="submit" type="submit" disabled={busy || !query}>
        {t(replace ? "projectSearch.preview" : "cm.find")}
      </button>
      {#if replace}
        <Button variant="primary" disabled={busy || !preview?.changes} onclick={() => apply(false)}>
          {t("cm.replaceAll")}
        </Button>
      {/if}
      {#if undo}
        <Button disabled={busy} onclick={() => apply(true)}>{t("projectSearch.undo")}</Button>
      {/if}
    </div>
  </form>
  <div class="summary" aria-live="polite">
    {#if error}<p class="error">{error}</p>
    {:else if busy}<p>{t("projectSearch.working")}</p>
    {:else if status}<p>{status}</p>
    {:else if preview}
      <p>{t("projectSearch.results", { count: preview.total, files: preview.files })}</p>
      {#if preview.matches.length < preview.total}
        <p>{t("projectSearch.limit", { count: preview.matches.length })}</p>
      {/if}
    {:else}<p>{t("projectSearch.scope")}</p>{/if}
  </div>
  {#if preview?.matches.length}
    <ul>
      {#each preview.matches as match (match)}
        <li>
          <button
            type="button"
            class="match"
            disabled={busy}
            onclick={() => openSource(match.file, match.line)}
          >
            <strong>{match.file}:{match.line}</strong>
            <code>{match.context}</code>
            {#if match.after !== null}
              <span class="diff">
                <del>{match.before || "∅"}</del><span aria-hidden="true">→</span><ins>
                  {match.after || "∅"}
                </ins>
              </span>
            {/if}
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .search {
    height: 100%;
    display: flex;
    flex-direction: column;
    min-width: 0;
    padding: 10px 8px 0;
    gap: 8px;
  }
  h2 {
    margin: 0;
    font-size: 13px;
  }
  form,
  .field {
    display: grid;
    gap: 6px;
  }
  input:not([type="checkbox"]) {
    width: 100%;
    min-width: 0;
    padding: 5px 6px;
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    color: var(--text);
    background: var(--editor);
    font: inherit;
  }
  .options,
  .actions,
  .diff {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    align-items: center;
  }
  .options label {
    display: flex;
    align-items: center;
    gap: 3px;
  }
  .options input {
    margin: 0;
  }
  .submit {
    height: 28px;
    padding: 0 12px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    color: var(--text);
    background: var(--editor);
    font: inherit;
    cursor: pointer;
  }
  .submit:disabled {
    color: var(--text-faint);
    cursor: default;
  }
  .summary {
    color: var(--text-muted);
    overflow-wrap: anywhere;
  }
  .summary p {
    margin: 0;
    white-space: pre-wrap;
  }
  .error {
    color: var(--text);
  }
  ul {
    overflow: auto;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    border-top: 1px solid var(--border);
  }
  .match {
    display: grid;
    gap: 2px;
    width: 100%;
    padding: 6px 3px;
    border: 0;
    background: transparent;
    color: var(--text);
    text-align: left;
    font: inherit;
    overflow-wrap: anywhere;
    cursor: pointer;
  }
  .match:hover {
    background: var(--accent-soft);
  }
  code,
  .diff {
    white-space: pre-wrap;
  }
  ins {
    color: var(--accent);
  }
</style>
