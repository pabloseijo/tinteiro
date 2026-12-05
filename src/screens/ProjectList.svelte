<script lang="ts">
  import { open } from "@tauri-apps/plugin-dialog";
  import { revealItemInDir } from "@tauri-apps/plugin-opener";
  import { language, t } from "../i18n/index.svelte";
  import type { ProjectSummary } from "../ipc/bindings/ProjectSummary";
  import type { TemplateInfo } from "../ipc/bindings/TemplateInfo";
  import {
    addProjects,
    createFromTemplate,
    importZip,
    listTemplates,
    scanForProjects,
  } from "../ipc/projects";
  import { showError } from "../state/feedback.svelte";
  import {
    type Filter,
    projects,
    refreshProjects,
    removeFromList,
    togglePin,
    visibleProjects,
  } from "../state/projects.svelte";
  import { openProject } from "../state/session.svelte";
  import AppMenu from "../ui/AppMenu.svelte";
  import Badge from "../ui/Badge.svelte";
  import Button from "../ui/Button.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import IconButton from "../ui/IconButton.svelte";

  const filters: Filter[] = ["all", "recent", "pinned"];
  let newOpen = $state(false);
  let templates = $state<TemplateInfo[]>([]);
  let templateId = $state("article");
  let projectName = $state("");
  let parentFolder = $state("");
  let foundOpen = $state(false);
  let foundProjects = $state<ProjectSummary[]>([]);
  let selectedFound = $state<string[]>([]);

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
    if (folder) parentFolder = folder;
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
    if (folder) await openProject(folder);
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
          class:active={projects.filter === filter}
          onclick={() => (projects.filter = filter)}
        >
          {t(`projects.filter.${filter}`)}
        </button>
      {/each}
    </nav>
    <main>
      <input
        type="search"
        placeholder={t("projects.search")}
        aria-label={t("projects.search")}
        bind:value={projects.search}
      />
      {#if projects.list.length === 0}
        <div class="empty">
          <h2>{t("projects.empty.title")}</h2>
          <p>{t("projects.empty.hint")}</p>
        </div>
      {:else}
        {@const shown = visibleProjects()}
        {#if shown.length === 0}
          <p class="empty">{t("projects.noMatch")}</p>
        {:else}
          <table>
            <thead>
              <tr>
                <th>{t("projects.col.name")}</th>
                <th>{t("projects.col.location")}</th>
                <th>{t("projects.col.opened")}</th>
                <th></th>
              </tr>
            </thead>
            <tbody>
              {#each shown as project (project.path)}
                <tr>
                  <td>
                    <button
                      type="button"
                      class="name"
                      disabled={!project.exists}
                      onclick={() => openProject(project.path)}
                    >
                      {project.name}
                    </button>
                    {#if !project.exists}<Badge>{t("projects.missing")}</Badge>{/if}
                  </td>
                  <td class="muted">{project.path}</td>
                  <td class="muted">{day(project.last_opened)}</td>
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
                      icon="x"
                      label={t("projects.remove")}
                      onclick={() => removeFromList(project)}
                    />
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
        {/if}
      {/if}
    </main>
  </div>
</div>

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

  main {
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 20px 24px;
    overflow: auto;
  }

  input {
    height: 32px;
    padding: 0 10px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--editor);
    color: var(--text);
    font: inherit;
  }

  table {
    width: 100%;
    border-collapse: collapse;
  }

  th {
    padding: 6px 8px;
    border-bottom: 1px solid var(--border);
    color: var(--text-muted);
    font-weight: 400;
    text-align: left;
  }

  td {
    padding: 6px 8px;
    border-bottom: 1px solid var(--border);
  }

  .muted {
    color: var(--text-muted);
  }

  .name {
    border: 0;
    background: transparent;
    color: var(--link);
    font: inherit;
    font-weight: 600;
    text-decoration: underline;
    cursor: pointer;
  }

  .name:disabled {
    color: var(--text-faint);
    text-decoration: none;
    cursor: default;
  }

  .actions {
    white-space: nowrap;
    text-align: right;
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
