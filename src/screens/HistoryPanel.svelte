<script lang="ts">
  import { save } from "@tauri-apps/plugin-dialog";
  import { language, t } from "../i18n/index.svelte";
  import type { FileDiff } from "../ipc/bindings/FileDiff";
  import type { HistoryVersion } from "../ipc/bindings/HistoryVersion";
  import type { RelPath } from "../ipc/bindings/RelPath";
  import {
    historyCompare,
    historyCompilePdf,
    historyDiff,
    historyExportZip,
    historyHasRestorePoint,
    historyList,
    historyRestore,
    historyRestoreProject,
    historySetLabel,
    historySnapshot,
  } from "../ipc/history";
  import ComparePdfDialog from "../pdf/ComparePdfDialog.svelte";
  import { closeForFileOperation, editProjectFiles } from "../state/editor.svelte";
  import { confirmAction, promptText, showError, showNotice } from "../state/feedback.svelte";
  import { reloadTree, session } from "../state/session.svelte";
  import Button from "../ui/Button.svelte";
  import IconButton from "../ui/IconButton.svelte";

  let { project, visible }: { project: string; visible: boolean } = $props();

  let versions = $state<HistoryVersion[]>([]);
  let selectedId = $state<string | null>(null);
  let compareTarget = $state<string>("parent");
  let diffs = $state<FileDiff[] | null>(null);
  let loading = $state(false);
  let compilingPdf = $state(false);
  let exportingZip = false;
  let hasRestorePoint = $state(false);
  let restoringProject = $state(false);
  let comparePdf = $state<{ label: string; bytes: ArrayBuffer } | null>(null);
  let listToken = 0;
  let diffToken = 0;

  const isGit = $derived(versions[0]?.source === "git");
  const selectedVersion = $derived(versions.find((version) => version.id === selectedId));

  function formatDate(seconds: number): string {
    return new Intl.DateTimeFormat(language.current, {
      dateStyle: "short",
      timeStyle: "short",
    }).format(new Date(seconds * 1000));
  }

  async function refresh(preferredId?: string): Promise<void> {
    const mine = ++listToken;
    loading = true;
    try {
      const [list, point] = await Promise.all([
        historyList(project),
        historyHasRestorePoint(project).catch((error) => {
          showError(error);
          return false;
        }),
      ]);
      if (mine !== listToken) return;
      versions = list;
      hasRestorePoint = point;
      if (
        compareTarget !== "parent" &&
        compareTarget !== "working" &&
        !list.some((version) => version.id === compareTarget)
      ) {
        compareTarget = "parent";
      }
      const versionId = preferredId ?? selectedId;
      const next = list.find((version) => version.id === versionId) ?? list[0];
      if (next) {
        await selectVersion(next.id);
      } else {
        selectedId = null;
        diffToken += 1;
        diffs = null;
      }
    } catch (error) {
      if (mine === listToken) showError(error);
    } finally {
      if (mine === listToken) loading = false;
    }
  }

  async function selectVersion(versionId: string): Promise<void> {
    selectedId = versionId;
    if (compareTarget === versionId) compareTarget = "parent";
    await loadDiff(versionId, compareTarget);
  }

  async function loadDiff(versionId: string, target: string): Promise<void> {
    const mine = ++diffToken;
    diffs = null;
    try {
      const result =
        target === "parent"
          ? await historyDiff(project, versionId)
          : await historyCompare(project, versionId, target === "working" ? null : target);
      if (mine === diffToken) diffs = result;
    } catch (error) {
      if (mine === diffToken) showError(error);
    }
  }

  let pdfCompareToken = 0;

  async function openPdfCompare(): Promise<void> {
    if (!selectedId || compilingPdf) return;
    const mine = ++pdfCompareToken;
    const activeProject = project;
    const version = versions.find((v) => v.id === selectedId);
    compilingPdf = true;
    try {
      const bytes = await historyCompilePdf(activeProject, selectedId);
      if (mine === pdfCompareToken && project === activeProject) {
        comparePdf = { label: version?.summary ?? selectedId, bytes };
      }
    } catch (error) {
      if (mine === pdfCompareToken && project === activeProject) showError(error);
    } finally {
      if (mine === pdfCompareToken) compilingPdf = false;
    }
  }

  async function takeSnapshot(): Promise<void> {
    const label = await promptText(t("history.snapshot"), t("history.save"), "");
    if (label === null) return;
    try {
      const created = await historySnapshot(project, label);
      await refresh(created?.id);
    } catch (error) {
      showError(error);
    }
  }

  async function exportVersion(): Promise<void> {
    if (!selectedId || exportingZip) return;
    const activeProject = project;
    const versionId = selectedId;
    exportingZip = true;
    try {
      const destination = await save({
        defaultPath: `history-${versionId.slice(0, 12)}.zip`,
        filters: [{ name: "ZIP", extensions: ["zip"] }],
      });
      if (destination) await historyExportZip(activeProject, versionId, destination);
    } catch (error) {
      showError(error);
    } finally {
      exportingZip = false;
    }
  }

  async function addLabel(): Promise<void> {
    if (!selectedId) return;
    const versionId = selectedId;
    const label = (await promptText(t("history.addLabel"), t("history.save")))?.trim();
    if (label) await setLabel(versionId, label, true);
  }

  async function setLabel(versionId: string, label: string, add: boolean): Promise<void> {
    try {
      await historySetLabel(project, versionId, label, add);
      await refresh();
    } catch (error) {
      showError(error);
    }
  }

  async function restore(versionId: string, path: RelPath, onlyMissing: boolean): Promise<void> {
    const activeProject = project;
    const action = t(onlyMissing ? "history.recover" : "history.restore");
    const confirmed = await confirmAction(
      t(onlyMissing ? "history.recoverTitle" : "history.restoreTitle"),
      t(onlyMissing ? "history.recoverMessage" : "history.restoreMessage", { path }),
      action,
    );
    if (!confirmed || session.project?.id !== activeProject || !closeForFileOperation(path)) return;
    try {
      await historyRestore(activeProject, versionId, path, onlyMissing);
      if (session.project?.id === activeProject) {
        await reloadTree();
        await refresh();
      }
    } catch (error) {
      showError(error);
    }
  }

  async function restoreProject(version: HistoryVersion | null): Promise<void> {
    if (restoringProject) return;
    const activeProject = project;
    const action = t(version ? "history.restoreProject" : "history.undoProjectRestore");
    const message = version
      ? t("history.restoreProjectMessage", { version: version.summary })
      : t("history.undoProjectRestoreMessage");
    if (!(await confirmAction(action, message, action)) || session.project?.id !== activeProject)
      return;
    restoringProject = true;
    try {
      const files = await editProjectFiles(activeProject, (protectedFiles) =>
        historyRestoreProject(activeProject, version?.id ?? null, protectedFiles),
      );
      showNotice(
        t(files.length ? "history.projectRestoreApplied" : "history.noChanges", {
          count: files.length,
        }),
      );
    } catch (error) {
      showError(error);
    } finally {
      if (session.project?.id === activeProject) {
        await reloadTree();
        await refresh();
      }
      restoringProject = false;
    }
  }

  $effect(() => {
    if (visible) void refresh();
  });
</script>

<div class="head">
  <span>{t("history.title")}</span>
  <span class="tools">
    {#if selectedVersion}
      <IconButton icon="tag" label={t("history.addLabel")} onclick={addLabel} />
      <IconButton icon="download" label={t("history.exportZip")} onclick={exportVersion} />
    {/if}
    {#if !isGit}
      <IconButton icon="plus" label={t("history.snapshot")} onclick={takeSnapshot} />
    {/if}
    <IconButton icon="refresh" label={t("history.refresh")} onclick={() => refresh()} />
  </span>
</div>

<div class="content">
  {#if loading && versions.length === 0}
    <p class="empty">{t("history.loading")}</p>
  {:else if versions.length === 0}
    <p class="empty">{t("history.empty")}</p>
  {:else}
    <ul class="versions" role="listbox" aria-label={t("history.title")}>
      {#each versions as version (version.id)}
        <li role="presentation">
          <button
            type="button"
            role="option"
            aria-selected={selectedId === version.id}
            class="version"
            class:selected={selectedId === version.id}
            onclick={() => selectVersion(version.id)}
          >
            <span class="summary">{version.summary}</span>
            <span class="meta">{formatDate(version.timestamp)}</span>
            {#if version.id !== selectedId && version.labels.length}
              <span class="meta version-labels">{version.labels.join(" · ")}</span>
            {/if}
          </button>
        </li>
      {/each}
    </ul>

    {#if selectedId}
      {@const versionId = selectedId}
      {#if selectedVersion?.labels.length}
        <ul class="labels">
          {#each selectedVersion.labels as label (label)}
            <li>
              <span>{label}</span>
              <IconButton
                icon="x"
                label={t("history.removeLabel", { label })}
                onclick={() => setLabel(versionId, label, false)}
              />
            </li>
          {/each}
        </ul>
      {/if}
      <div class="compare-bar">
        <select
          aria-label={t("history.compareWith")}
          value={compareTarget}
          onchange={(e) => {
            compareTarget = e.currentTarget.value;
            if (selectedId) void loadDiff(selectedId, compareTarget);
          }}
        >
          <option value="parent">{t("history.compareParent")}</option>
          <option value="working">{t("history.compareWorking")}</option>
          {#each versions.filter((v) => v.id !== selectedId) as other (other.id)}
            <option value={other.id}>{other.summary}</option>
          {/each}
        </select>
        <Button disabled={compilingPdf} onclick={openPdfCompare}>
          {t("history.comparePdf")}
        </Button>
      </div>
      {#if selectedVersion}
        {@const version = selectedVersion}
        <div class="restore-project-bar">
          <Button disabled={restoringProject} onclick={() => restoreProject(version)}>
            {t("history.restoreProject")}
          </Button>
          {#if hasRestorePoint}
            <Button disabled={restoringProject} onclick={() => restoreProject(null)}>
              {t("history.undoProjectRestore")}
            </Button>
          {/if}
        </div>
      {/if}
      {#if diffs}
        <div class="diffs">
          {#each diffs as diff (diff.path)}
            {@const onlyMissing = compareTarget === "working" && diff.removed}
            <div class="file">
              <div class="file-head">
                <span class="path" title={diff.path}>{diff.path}</span>
                {#if compareTarget === "parent" ? !diff.removed : !diff.added}
                  <Button onclick={() => restore(versionId, diff.path, onlyMissing)}>
                    {t(onlyMissing ? "history.recover" : "history.restore")}
                  </Button>
                {/if}
              </div>
              {#if diff.lines.length > 0}
                <pre class="lines">{#each diff.lines as line, i (i)}<span class="line {line.kind}"
                      >{line.kind === "added"
                        ? "+"
                        : line.kind === "removed"
                          ? "-"
                          : " "} {line.text}
</span>{/each}</pre>
              {:else}
                <p class="binary">{t("history.binaryOrEmpty")}</p>
              {/if}
            </div>
          {:else}
            <p class="empty">{t("history.noChanges")}</p>
          {/each}
        </div>
      {/if}
    {/if}
  {/if}
</div>

{#if comparePdf}
  <ComparePdfDialog
    versionLabel={comparePdf.label}
    historicalBytes={comparePdf.bytes}
    onclose={() => (comparePdf = null)}
  />
{/if}

<style>
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 36px;
    padding: 0 8px 0 12px;
    color: var(--text-muted);
    font-weight: 600;
    border-bottom: 1px solid var(--border);
  }

  .tools {
    display: flex;
    gap: 2px;
  }

  .content {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
    overflow: hidden;
  }

  .versions {
    margin: 0;
    padding: 4px 0;
    list-style: none;
    max-height: 40%;
    overflow: auto;
    border-bottom: 1px solid var(--border);
  }

  .version {
    display: flex;
    flex-direction: column;
    gap: 2px;
    width: 100%;
    padding: 6px 12px;
    border: 0;
    background: transparent;
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  .version:hover {
    background: var(--accent-soft);
  }

  .version.selected {
    background: var(--selection);
  }

  .summary {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .meta {
    font-size: 11px;
    color: var(--text-muted);
  }

  .version-labels {
    overflow-wrap: anywhere;
  }

  .labels {
    display: flex;
    flex-wrap: wrap;
    flex: 0 1 auto;
    gap: 4px;
    max-height: 88px;
    overflow: auto;
    margin: 0;
    padding: 4px 8px;
    list-style: none;
    border-bottom: 1px solid var(--border);
  }

  .labels li {
    display: flex;
    align-items: center;
    gap: 2px;
    max-width: 100%;
    padding-left: 6px;
    border-radius: var(--radius-sm);
    background: var(--selection);
    overflow-wrap: anywhere;
  }

  .compare-bar {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 8px;
    border-bottom: 1px solid var(--border);
    background: var(--bg);
  }

  .compare-bar select {
    flex: 1;
    min-width: 0;
    height: 26px;
    border: 1px solid var(--border);
    border-radius: 4px;
    background: var(--editor);
    color: var(--text);
    font: inherit;
    font-size: 12px;
  }

  .restore-project-bar {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    padding: 6px 8px;
    border-bottom: 1px solid var(--border);
  }

  .diffs {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 8px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .file {
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--editor);
    overflow: hidden;
  }

  .file-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    padding: 4px 8px;
    background: var(--bg);
    border-bottom: 1px solid var(--border);
  }

  .path {
    font-size: 12px;
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .lines {
    margin: 0;
    padding: 6px 0;
    overflow-x: auto;
    font-family: "JetBrains Mono", ui-monospace, monospace;
    font-size: 12px;
    line-height: 1.45;
  }

  .line {
    display: block;
    padding: 0 8px;
    white-space: pre;
  }

  .line.added {
    background: color-mix(in srgb, var(--success) 16%, transparent);
  }

  .line.removed {
    background: color-mix(in srgb, var(--error) 16%, transparent);
  }

  .line.context {
    color: var(--text-muted);
  }

  .empty,
  .binary {
    margin: 0;
    padding: 12px;
    color: var(--text-faint);
    font-size: 12px;
  }
</style>
