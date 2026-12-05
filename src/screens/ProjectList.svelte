<script lang="ts">
  import { open, save } from "@tauri-apps/plugin-dialog";
  import { revealItemInDir } from "@tauri-apps/plugin-opener";
  import { language, t } from "../i18n/index.svelte";
  import type { ProjectSummary } from "../ipc/bindings/ProjectSummary";
  import type { TemplateInfo } from "../ipc/bindings/TemplateInfo";
  import {
    addProjects,
    createFromTemplate,
    duplicateProject,
    exportProjectPdf,
    exportProjectZip,
    importZip,
    listTemplates,
    scanForProjects,
  } from "../ipc/projects";
  import { showError } from "../state/feedback.svelte";
  import {
    addTag,
    allTags,
    type Filter,
    projects,
    refreshProjects,
    removeFromList,
    removeTag,
    setArchived,
    type SortBy,
    togglePin,
    visibleProjects,
  } from "../state/projects.svelte";
  import { projectTimestamp } from "../state/workspace";
  import { openProject } from "../state/session.svelte";
  import AppMenu from "../ui/AppMenu.svelte";
  import Badge from "../ui/Badge.svelte";
  import Button from "../ui/Button.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import IconButton from "../ui/IconButton.svelte";
  import Menu, { below, type MenuItem } from "../ui/Menu.svelte";

  const PAGE_SIZE = 25;
  const filters: Filter[] = ["all", "recent", "pinned", "archived"];

  let newOpen = $state(false);
  let templates = $state<TemplateInfo[]>([]);
  let templateId = $state("article");
  let projectName = $state("");
  let parentFolder = $state("");

  let foundOpen = $state(false);
  let foundProjects = $state<ProjectSummary[]>([]);
  let selectedFound = $state<string[]>([]);

  let selected = $state<string[]>([]);
  let limit = $state(PAGE_SIZE);
  let rowMenu = $state<{ x: number; y: number; items: MenuItem[] } | null>(null);

  let tagDialogPaths = $state<string[] | null>(null);
  let tagDraft = $state("");

  const tags = $derived(allTags());
  const shown = $derived(visibleProjects());
  const paged = $derived(shown.slice(0, limit));
  const remaining = $derived(Math.max(0, shown.length - paged.length));
  const allPagedSelected = $derived(
    paged.length > 0 && paged.every((p) => selected.includes(p.path)),
  );

  function selectFilter(filter: Filter) {
    projects.filter = filter;
    projects.tag = null;
    limit = PAGE_SIZE;
    selected = [];
  }

  function selectTag(tag: string) {
    projects.tag = projects.tag === tag ? null : tag;
    limit = PAGE_SIZE;
    selected = [];
  }

  function toggleRow(path: string) {
    if (selected.includes(path)) selected = selected.filter((item) => item !== path);
    else selected = [...selected, path];
  }

  function toggleSelectAll() {
    if (allPagedSelected) selected = [];
    else selected = paged.map((p) => p.path);
  }

  async function openNewDialog() {
    try {
      templates = await listTemplates();
      templateId = templates[0]?.id ?? "blank";
      projectName = "";
      parentFolder = "";
      newOpen = true;
    } catch (error) {
      showError(error);
    }
  }

  async function chooseParent() {
    const folder = await open({ directory: true });
    if (folder && !Array.isArray(folder)) parentFolder = folder;
  }

  async function createProject() {
    const trimmed = projectName.trim();
    if (!parentFolder) return;
    const sep = parentFolder.includes("\\") ? "\\" : "/";
    const dest = trimmed ? `${parentFolder.replace(/[\\/]+$/, "")}${sep}${trimmed}` : parentFolder;
    try {
      const snapshot = await createFromTemplate(templateId, dest);
      newOpen = false;
      await openProject(snapshot.root);
    } catch (error) {
      showError(error);
    }
  }

  async function chooseFolder() {
    const folder = await open({ directory: true });
    if (folder && !Array.isArray(folder)) await openProject(folder);
  }

  async function importZipProject() {
    try {
      const archive = await open({
        filters: [{ name: "ZIP", extensions: ["zip"] }],
      });
      if (!archive || Array.isArray(archive)) return;
      const dest = await open({ directory: true });
      if (!dest || Array.isArray(dest)) return;
      const snapshot = await importZip(archive, dest);
      await openProject(snapshot.root);
    } catch (error) {
      showError(error);
    }
  }

  async function findProjectsOnDisk() {
    try {
      const folder = await open({ directory: true });
      if (!folder || Array.isArray(folder)) return;
      const existing = new Set(projects.list.map((p) => p.path));
      const discovered = (await scanForProjects(folder, 4)).filter((p) => !existing.has(p.path));
      foundProjects = discovered;
      selectedFound = discovered.map((p) => p.path);
      foundOpen = true;
    } catch (error) {
      showError(error);
    }
  }

  function toggleFound(path: string) {
    if (selectedFound.includes(path)) {
      selectedFound = selectedFound.filter((item) => item !== path);
    } else {
      selectedFound = [...selectedFound, path];
    }
  }

  async function confirmAddFound() {
    if (!selectedFound.length) return;
    try {
      await addProjects(selectedFound);
      foundOpen = false;
      await refreshProjects();
    } catch (error) {
      showError(error);
    }
  }

  function openTagDialog(paths: string[]) {
    tagDialogPaths = paths;
    tagDraft = "";
  }

  async function submitTag() {
    if (!tagDialogPaths || !tagDraft.trim()) return;
    const targets = tagDialogPaths;
    const tag = tagDraft.trim();
    tagDialogPaths = null;
    await addTag(targets, tag);
  }

  async function bulkArchive(archived: boolean) {
    const targets = [...selected];
    selected = [];
    await setArchived(targets, archived);
  }

  async function bulkExportZip() {
    if (!selected.length) return;
    try {
      const folder = await open({ directory: true });
      if (!folder || Array.isArray(folder)) return;
      const sep = folder.includes("\\") ? "\\" : "/";
      const base = folder.replace(/[\\/]+$/, "");
      for (const path of selected) {
        const proj = projects.list.find((p) => p.path === path);
        if (!proj || !proj.exists) continue;
        await exportProjectZip(proj.path, `${base}${sep}${proj.name}.zip`);
      }
      selected = [];
    } catch (error) {
      showError(error);
    }
  }

  async function duplicateOne(project: ProjectSummary) {
    try {
      const dest = await open({ directory: true });
      if (!dest || Array.isArray(dest)) return;
      const sep = dest.includes("\\") ? "\\" : "/";
      const target = `${dest.replace(/[\\/]+$/, "")}${sep}${project.name}-copy`;
      await duplicateProject(project.path, target);
      await refreshProjects();
    } catch (error) {
      showError(error);
    }
  }

  async function downloadOneZip(project: ProjectSummary) {
    try {
      const dest = await save({
        defaultPath: `${project.name}.zip`,
        filters: [{ name: "ZIP", extensions: ["zip"] }],
      });
      if (dest) await exportProjectZip(project.path, dest);
    } catch (error) {
      showError(error);
    }
  }

  async function downloadOnePdf(project: ProjectSummary) {
    try {
      const dest = await save({
        defaultPath: `${project.name}.pdf`,
        filters: [{ name: "PDF", extensions: ["pdf"] }],
      });
      if (dest) await exportProjectPdf(project.path, dest);
    } catch (error) {
      showError(error);
    }
  }

  function openRowMenu(event: MouseEvent, project: ProjectSummary) {
    rowMenu = {
      ...below(event.currentTarget as Element),
      items: [
        {
          label: t("projects.tagAdd"),
          icon: "plus",
          onclick: () => openTagDialog([project.path]),
        },
        ...(project.exists
          ? [
              {
                label: t("projects.duplicate"),
                icon: "files",
                onclick: () => void duplicateOne(project),
              } as const,
              {
                label: t("archive.exportZip"),
                icon: "folder",
                onclick: () => void downloadOneZip(project),
              } as const,
              {
                label: t("archive.downloadPdf"),
                icon: "file",
                onclick: () => void downloadOnePdf(project),
              } as const,
            ]
          : []),
        "separator",
        {
          label: project.archived ? t("projects.unarchive") : t("projects.archive"),
          onclick: () => void setArchived([project.path], !project.archived),
        },
        {
          label: t("projects.remove"),
          icon: "x",
          onclick: () => void removeFromList(project),
        },
      ],
    };
  }

  const reveal = (path: string) => revealItemInDir(path).catch(showError);
  const day = (seconds: number) =>
    seconds ? new Date(seconds * 1000).toLocaleDateString(language.current) : "";
</script>

<div class="screen">
  <header>
    <AppMenu />
  </header>
  <div class="body">
    <nav>
      <Button variant="primary" onclick={openNewDialog}>{t("projects.new")}</Button>
      <Button onclick={chooseFolder}>{t("projects.open")}</Button>
      <Button onclick={importZipProject}>{t("archive.importZip")}</Button>
      <Button onclick={findProjectsOnDisk}>{t("projects.find")}</Button>
      {#each filters as filter (filter)}
        <button
          type="button"
          class:active={projects.filter === filter && !projects.tag}
          onclick={() => selectFilter(filter)}
        >
          {t(`projects.filter.${filter}`)}
        </button>
      {/each}
      {#if tags.length > 0}
        <div class="section-label">{t("projects.tags")}</div>
        {#each tags as tag (tag)}
          <button type="button" class:active={projects.tag === tag} onclick={() => selectTag(tag)}>
            # {tag}
          </button>
        {/each}
      {/if}
    </nav>
    <main>
      <div class="toolbar">
        <input
          type="search"
          placeholder={t("projects.search")}
          aria-label={t("projects.search")}
          bind:value={projects.search}
        />
        <label class="sort">
          <span>{t("projects.sort.label")}</span>
          <select
            value={projects.sort}
            onchange={(e) =>
              (projects.sort = (e.currentTarget as HTMLSelectElement).value as SortBy)}
          >
            <option value="modified">{t("projects.sort.modified")}</option>
            <option value="title">{t("projects.sort.title")}</option>
          </select>
        </label>
      </div>

      {#if selected.length > 0}
        <div class="bulk-bar">
          <span>{t("projects.selected", { count: selected.length })}</span>
          <Button onclick={() => openTagDialog([...selected])}>{t("projects.tagAdd")}</Button>
          <Button onclick={() => void bulkArchive(projects.filter !== "archived")}>
            {projects.filter === "archived" ? t("projects.unarchive") : t("projects.archive")}
          </Button>
          <Button onclick={() => void bulkExportZip()}>{t("projects.exportZipBulk")}</Button>
          <Button onclick={() => (selected = [])}>{t("projects.clearSelection")}</Button>
        </div>
      {/if}

      {#if projects.list.length === 0}
        <div class="empty">
          <h2>{t("projects.empty.title")}</h2>
          <p>{t("projects.empty.hint")}</p>
        </div>
      {:else if shown.length === 0}
        <p class="empty">{t("projects.noMatch")}</p>
      {:else}
        <table>
          <thead>
            <tr>
              <th class="check-col">
                <input
                  type="checkbox"
                  checked={allPagedSelected}
                  onchange={toggleSelectAll}
                  aria-label={t("projects.selected", { count: paged.length })}
                />
              </th>
              <th>{t("projects.col.name")}</th>
              <th>{t("projects.col.location")}</th>
              <th>{t("projects.col.modified")}</th>
              <th></th>
            </tr>
          </thead>
          <tbody>
            {#each paged as project (project.path)}
              <tr>
                <td class="check-col">
                  <input
                    type="checkbox"
                    checked={selected.includes(project.path)}
                    onchange={() => toggleRow(project.path)}
                    aria-label={project.name}
                  />
                </td>
                <td>
                  <div class="name-cell">
                    <button
                      type="button"
                      class="name"
                      disabled={!project.exists}
                      onclick={() => openProject(project.path)}
                    >
                      {project.name}
                    </button>
                    {#if project.origin === "imported"}
                      <Badge>{t("projects.origin.imported")}</Badge>
                    {/if}
                    {#if !project.exists}<Badge>{t("projects.missing")}</Badge>{/if}
                    {#each project.tags as tag (tag)}
                      <span class="tag-chip">
                        {tag}
                        <button
                          type="button"
                          class="tag-x"
                          aria-label={t("projects.tagRemove", { tag })}
                          onclick={() => void removeTag(project.path, tag)}
                        >
                          ×
                        </button>
                      </span>
                    {/each}
                  </div>
                </td>
                <td class="muted">{project.path}</td>
                <td class="muted">{day(projectTimestamp(project))}</td>
                <td class="actions">
                  <IconButton
                    icon="folderSearch"
                    label={t("projects.reveal")}
                    onclick={() => reveal(project.path)}
                  />
                  <IconButton
                    icon={project.pinned ? "pinOff" : "pin"}
                    label={project.pinned ? t("projects.unpin") : t("projects.pin")}
                    active={project.pinned}
                    onclick={() => togglePin(project)}
                  />
                  <IconButton
                    icon="menu"
                    label={t("projects.moreActions")}
                    onclick={(e) => openRowMenu(e, project)}
                  />
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
        {#if remaining > 0}
          <div class="show-more">
            <Button onclick={() => (limit += PAGE_SIZE)}>
              {t("projects.showMore", { remaining })}
            </Button>
          </div>
        {/if}
      {/if}
    </main>
  </div>
</div>

{#if rowMenu}
  <Menu x={rowMenu.x} y={rowMenu.y} items={rowMenu.items} onclose={() => (rowMenu = null)} />
{/if}

{#if newOpen}
  <Dialog title={t("projects.newTitle")} onclose={() => (newOpen = false)}>
    <div class="new-form">
      <label>
        {t("projects.template")}
        <select bind:value={templateId}>
          {#each templates as item (item.id)}
            <option value={item.id}>{item.name}</option>
          {/each}
        </select>
      </label>
      <label>
        {t("projects.folderName")}
        <input bind:value={projectName} placeholder={t("projects.folderNameHint")} />
      </label>
      <div class="loc">
        <span class="muted">{parentFolder || t("projects.chooseLocation")}</span>
        <Button onclick={chooseParent}>{t("projects.browse")}</Button>
      </div>
    </div>
    {#snippet actions()}
      <Button onclick={() => (newOpen = false)}>{t("dialog.cancel")}</Button>
      <Button variant="primary" disabled={!parentFolder} onclick={createProject}>
        {t("dialog.create")}
      </Button>
    {/snippet}
  </Dialog>
{/if}

{#if foundOpen}
  <Dialog title={t("projects.findTitle")} onclose={() => (foundOpen = false)}>
    {#if foundProjects.length === 0}
      <p class="muted">{t("projects.findEmpty")}</p>
    {:else}
      <ul class="found-list">
        {#each foundProjects as item (item.path)}
          <li>
            <label class="found-item">
              <input
                type="checkbox"
                checked={selectedFound.includes(item.path)}
                onchange={() => toggleFound(item.path)}
              />
              <span class="found-meta">
                <strong>{item.name}</strong>
                <span class="muted">{item.path}</span>
              </span>
            </label>
          </li>
        {/each}
      </ul>
    {/if}
    {#snippet actions()}
      <Button onclick={() => (foundOpen = false)}>{t("dialog.cancel")}</Button>
      {#if foundProjects.length > 0}
        <Button variant="primary" disabled={selectedFound.length === 0} onclick={confirmAddFound}>
          {t("projects.findAdd", { count: selectedFound.length })}
        </Button>
      {/if}
    {/snippet}
  </Dialog>
{/if}

{#if tagDialogPaths}
  <Dialog title={t("projects.tagAdd")} onclose={() => (tagDialogPaths = null)}>
    <div class="new-form">
      <label>
        {t("projects.tagPrompt")}
        <input
          bind:value={tagDraft}
          onkeydown={(e) => {
            if (e.key === "Enter") void submitTag();
          }}
        />
      </label>
    </div>
    {#snippet actions()}
      <Button onclick={() => (tagDialogPaths = null)}>{t("dialog.cancel")}</Button>
      <Button variant="primary" disabled={!tagDraft.trim()} onclick={() => void submitTag()}>
        {t("projects.tagAdd")}
      </Button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .screen {
    display: grid;
    grid-template-rows: 40px 1fr;
    height: 100vh;
  }

  header {
    display: flex;
    align-items: center;
    padding: 0 8px;
    background: var(--bg);
    border-bottom: 1px solid var(--border);
  }

  .body {
    display: grid;
    grid-template-columns: 220px 1fr;
    min-height: 0;
  }

  nav {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: 4px;
    padding: 16px 12px;
    background: var(--panel);
    border-right: 1px solid var(--border);
    overflow: auto;
  }

  nav :global(button:first-child) {
    justify-content: center;
    margin-bottom: 12px;
  }

  nav > button:not(:first-child) {
    height: 28px;
    padding: 0 8px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--text-muted);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  nav > button.active {
    background: var(--accent-soft);
    color: var(--text);
    font-weight: 600;
  }

  .section-label {
    margin: 12px 8px 4px;
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--text-muted);
  }

  main {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 20px 24px;
    overflow: auto;
  }

  .toolbar {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .toolbar input[type="search"] {
    flex: 1;
    max-width: 360px;
    height: 32px;
    padding: 0 10px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--editor);
    color: var(--text);
    font: inherit;
  }

  .sort {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--text-muted);
    font-size: 12px;
  }

  .sort select {
    height: 30px;
    padding: 0 8px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--editor);
    color: var(--text);
    font: inherit;
  }

  .bulk-bar {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
    padding: 8px 12px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--panel);
    font-size: 13px;
  }

  table {
    width: 100%;
    border-collapse: collapse;
  }

  th,
  td {
    padding: 8px;
    border-bottom: 1px solid var(--border);
    text-align: left;
    vertical-align: middle;
  }

  th {
    color: var(--text-muted);
    font-size: 12px;
    font-weight: 500;
  }

  .check-col {
    width: 28px;
    text-align: center;
  }

  .name-cell {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
  }

  .name {
    border: 0;
    padding: 0;
    background: transparent;
    color: var(--text);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }

  .name:hover:not(:disabled) {
    color: var(--accent);
  }

  .name:disabled {
    color: var(--text-muted);
    cursor: default;
  }

  .tag-chip {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 1px 6px;
    border-radius: 999px;
    background: var(--accent-soft);
    color: var(--text);
    font-size: 11px;
  }

  .tag-x {
    border: 0;
    padding: 0;
    background: transparent;
    color: var(--text-muted);
    cursor: pointer;
    font-size: 12px;
    line-height: 1;
  }

  .tag-x:hover {
    color: var(--text);
  }

  .muted {
    color: var(--text-muted);
    font-size: 12px;
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 2px;
  }

  .show-more {
    display: flex;
    justify-content: center;
    padding-top: 4px;
  }

  .empty {
    margin: 48px auto;
    max-width: 380px;
    color: var(--text-muted);
    text-align: center;
  }

  h2 {
    margin: 0 0 8px;
    color: var(--text);
    font-size: 16px;
  }

  .new-form {
    display: grid;
    gap: 10px;
  }

  .new-form label {
    display: grid;
    gap: 4px;
    color: var(--text-muted);
    font-size: 12px;
  }

  .new-form select,
  .new-form input {
    height: 28px;
    padding: 0 8px;
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    background: var(--editor);
    color: var(--text);
    font: inherit;
  }

  .loc {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .found-list {
    list-style: none;
    margin: 0;
    padding: 0;
    max-height: 260px;
    overflow: auto;
    display: grid;
    gap: 6px;
  }

  .found-item {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    cursor: pointer;
  }

  .found-meta {
    display: grid;
    gap: 2px;
    font-size: 12px;
    word-break: break-all;
  }
</style>
