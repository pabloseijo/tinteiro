<script lang="ts">
  import { t } from "../i18n/index.svelte";
  import type { OutlineEntry } from "../ipc/bindings/OutlineEntry";
  import type { ProjectSnapshot } from "../ipc/bindings/ProjectSnapshot";
  import type { TreeEntry } from "../ipc/bindings/TreeEntry";
  import { getIndex } from "../ipc/projects";
  import { buffers, openSource } from "../state/editor.svelte";
  import { showError } from "../state/feedback.svelte";
  import Icon from "../ui/Icon.svelte";

  let { project }: { project: ProjectSnapshot } = $props();
  let expanded = $state(true);
  let outline = $state.raw<OutlineEntry[] | undefined>();
  const baseLevel = $derived(outline?.reduce((min, item) => Math.min(min, item.level), 4) ?? 0);
  const isSource = (file: string) => /\.(tex|ltx)$/i.test(file);
  function sources(entries: TreeEntry[]): string[] {
    return entries.flatMap((entry) =>
      entry.is_dir ? sources(entry.children) : isSource(entry.path) ? [entry.path] : [],
    );
  }
  const files = $derived(sources(project.tree));

  $effect(() => {
    if (!expanded) return;
    // A fresh project snapshot also arrives when the file tree or main document changes.
    const snapshot = project;
    const sourceFiles = files;
    const drafts = [...buffers.values()]
      .filter((buffer) => buffer.project === snapshot.id && buffer.dirty && isSource(buffer.path))
      .map((buffer) => ({ file: buffer.path, doc: buffer.indexText }));
    let active = true;
    const timer = setTimeout(() => {
      void getIndex(
        snapshot.id,
        sourceFiles,
        drafts.map(({ file, doc }) => ({ file, text: doc.toString() })),
      )
        .then((index) => {
          if (active) outline = index.outline;
        })
        .catch((error: unknown) => {
          if (!active) return;
          outline = [];
          showError(error);
        });
    }, 180);
    return () => {
      active = false;
      clearTimeout(timer);
    };
  });
</script>

<details class="outline" bind:open={expanded}>
  <summary>
    <Icon name={expanded ? "chevronDown" : "chevronRight"} />
    {t("outline.title")}
  </summary>
  {#if outline?.length}
    <ul>
      {#each outline as item, index (index)}
        <li>
          <button
            type="button"
            title={`${item.title} — ${item.file}:${item.line}`}
            style:padding-inline-start="{12 + 12 * (item.level - baseLevel)}px"
            onclick={() => openSource(item.file, item.line)}
          >
            {item.title}
          </button>
        </li>
      {/each}
    </ul>
  {:else}
    <p>{t(outline ? "outline.empty" : "outline.loading")}</p>
  {/if}
</details>

<style>
  .outline {
    flex: none;
    max-height: 45%;
    overflow: auto;
    border-top: 1px solid var(--border);
  }

  summary {
    position: sticky;
    top: 0;
    z-index: 1;
    display: flex;
    align-items: center;
    gap: 6px;
    min-height: 30px;
    padding: 0 8px;
    list-style: none;
    background: var(--panel);
    color: var(--text-muted);
    font-weight: 600;
    cursor: pointer;
  }

  summary::-webkit-details-marker {
    display: none;
  }

  ul {
    margin: 0 0 4px;
    padding: 0;
    list-style: none;
  }

  button {
    display: block;
    width: 100%;
    min-height: 26px;
    overflow: hidden;
    padding-inline-end: 8px;
    border: 0;
    background: transparent;
    color: var(--text);
    font: inherit;
    text-align: start;
    text-overflow: ellipsis;
    white-space: nowrap;
    cursor: pointer;
  }

  button:hover,
  button:focus-visible {
    background: var(--accent-soft);
  }

  button:focus-visible {
    outline-offset: -2px;
  }

  p {
    margin: 4px 12px 10px;
    color: var(--text-muted);
  }
</style>
