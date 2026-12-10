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
    importTemplate,
    importZip,
    listTemplates,
    scanForProjects,
  } from "../ipc/projects";
  import { shareJoin } from "../ipc/share";
  import { vaultPublishProject, vaultStatus } from "../ipc/vault";
  import type { VaultStatus } from "../ipc/bindings/VaultStatus";
  import { parseInviteMeta } from "../state/collabUtils";
  import { consumeDeepLink, deepLinkState } from "../state/deepLink.svelte";
  import { showError } from "../state/feedback.svelte";
  import {
    addTag,
    allTags,
    allTrashedProjects,
    deletePermanently,
    deleteReferencePermanently,
    type Filter,
    projects,
    refreshProjects,
    removeFromList,
    removeTag,
    restoreFromTrash,
    restoreReferenceFromTrash,
    setArchived,
    type SortBy,
    togglePin,
    updateTrashRetention,
    visibleProjects,
  } from "../state/projects.svelte";
  import { projectTimestamp } from "../state/workspace";
  import { openProject } from "../state/session.svelte";
  import AppMenu from "../ui/AppMenu.svelte";
  import Badge from "../ui/Badge.svelte";
  import BrandMark from "../ui/BrandMark.svelte";
  import Button from "../ui/Button.svelte";
  import CloudVaultDialog from "../ui/CloudVaultDialog.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import IconButton from "../ui/IconButton.svelte";
  import Menu, { below, type MenuItem } from "../ui/Menu.svelte";
  import LibraryPanel from "./LibraryPanel.svelte";
  import TemplatesGallery from "./TemplatesGallery.svelte";

  const PAGE_SIZE = 25;
  const filters: Filter[] = [
    "all",
    "recent",
    "pinned",
    "shared",
    "templates",
    "archived",
    "library",
    "trash",
  ];

  let newOpen = $state(false);
  let templates = $state<TemplateInfo[]>([]);
  let templateId = $state("article");
  let projectName = $state("");
  let parentFolder = $state("");
  const selectedTemplate = $derived(templates.find((item) => item.id === templateId));

  let foundOpen = $state(false);
  let foundProjects = $state<ProjectSummary[]>([]);
  let selectedFound = $state<string[]>([]);

  let selected = $state<string[]>([]);
  let limit = $state(PAGE_SIZE);
  let rowMenu = $state<{ x: number; y: number; items: MenuItem[] } | null>(null);

  let tagDialogPaths = $state<string[] | null>(null);
  let tagDraft = $state("");

  let trashTab = $state<"projects" | "references">("projects");
  let deleteConfirm = $state<ProjectSummary | null>(null);
  let deleteAlsoFolder = $state(false);

  let joinOpen = $state(false);
  let joinLink = $state("");
  let joinFolder = $state("");
  let vaultInitialLink = $state("");

  $effect(() => {
    if (!deepLinkState.pending) return;
    const action = consumeDeepLink();
    if (!action) return;
    if (action.kind === "join") {
      joinLink = action.url;
      joinFolder = "";
      joinOpen = true;
    } else if (action.kind === "vault") {
      vaultInitialLink = action.url;
      vaultOpen = true;
    } else if (action.kind === "template") {
      projects.filter = "templates";
      void openNewDialogWithTemplate(action.templateId);
    }
  });

  async function openNewDialogWithTemplate(id: string) {
    try {
      templates = await listTemplates();
      templateId = templates.some((item) => item.id === id) ? id : (templates[0]?.id ?? "blank");
      projectName = "";
      parentFolder = "";
      newOpen = true;
    } catch (error) {
      showError(error);
    }
  }
  let joining = $state(false);
  let vaultOpen = $state(false);
  let vaultInfo = $state<VaultStatus | null>(null);
  const cloudOnlyCount = $derived(
    vaultInfo ? vaultInfo.projects.filter((p) => !p.local_path).length : 0,
  );

  function refreshVault(): void {
    void vaultStatus()
      .then((info) => {
        vaultInfo = info;
      })
      .catch(() => {
        // Offline or unconfigured vault stays silent.
      });
  }

  $effect(() => {
    refreshVault();
  });

  async function publishToVault(project: ProjectSummary): Promise<void> {
    if (!vaultInfo) {
      vaultOpen = true;
      return;
    }
    try {
      vaultInfo = await vaultPublishProject(project.path);
      await refreshProjects();
    } catch (error) {
      showError(error);
    }
  }

  const tags = $derived(allTags());
  const trashedList = $derived(allTrashedProjects());
  const trashCount = $derived(trashedList.length + projects.trash.references.length);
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

  async function importLocalTemplate() {
    try {
      const folder = await open({ directory: true });
      if (!folder || Array.isArray(folder)) return;
      const base =
        folder
          .replace(/[\\/]+$/, "")
          .split(/[\\/]/)
          .at(-1) ?? "Custom";
      const imported = await importTemplate(folder, base);
      templates = await listTemplates();
      templateId = imported.id;
    } catch (error) {
      showError(error);
    }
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
                label: t("vault.publish"),
                icon: "refresh",
                onclick: () => void publishToVault(project),
              } as const,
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

  async function chooseJoinFolder() {
    const folder = await open({ directory: true });
    if (folder && !Array.isArray(folder)) joinFolder = folder;
  }

  async function confirmJoin() {
    if (!parseInviteMeta(joinLink) || !joinFolder || joining) return;
    joining = true;
    try {
      const snapshot = await shareJoin(joinLink.trim(), joinFolder);
      joinOpen = false;
      joinLink = "";
      joinFolder = "";
      await openProject(snapshot.root);
    } catch (error) {
      showError(error);
    } finally {
      joining = false;
    }
  }

  function askPermanentDelete(project: ProjectSummary) {
    deleteConfirm = project;
    deleteAlsoFolder = false;
  }

  async function confirmPermanentDelete() {
    if (!deleteConfirm) return;
    const target = deleteConfirm;
    const wipeFolder = deleteAlsoFolder;
    deleteConfirm = null;
    await deletePermanently([target.path], wipeFolder);
  }

  const reveal = (path: string) => revealItemInDir(path).catch(showError);
  const day = (seconds: number) =>
    seconds ? new Date(seconds * 1000).toLocaleDateString(language.current) : "";
</script>

<div class="screen">
  <header>
    <AppMenu />
    <div class="brand">
      <BrandMark size={20} />
      <span class="brand-name">Tinteiro</span>
    </div>
  </header>
  <div class="body">
    <nav>
      <Button variant="primary" onclick={openNewDialog}>{t("projects.new")}</Button>
      <Button onclick={chooseFolder}>{t("projects.open")}</Button>
      <Button onclick={importZipProject}>{t("archive.importZip")}</Button>
      <Button onclick={() => (joinOpen = true)}>{t("share.join")}</Button>
      <Button onclick={() => (vaultOpen = true)}>
        {t("vault.button")}{#if cloudOnlyCount > 0}
          ({cloudOnlyCount}){/if}
      </Button>
      <Button onclick={findProjectsOnDisk}>{t("projects.find")}</Button>
      {#each filters as filter (filter)}
        <button
          type="button"
          class:active={projects.filter === filter && !projects.tag}
          onclick={() => selectFilter(filter)}
        >
          {t(`projects.filter.${filter}`)}{#if filter === "trash" && trashCount > 0}
            ({trashCount}){/if}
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
      {#if projects.filter === "templates"}
        <TemplatesGallery />
      {:else if projects.filter === "library"}
        <LibraryPanel onchanged={() => void refreshProjects()} />
      {:else if projects.filter === "trash"}
        <div class="trash-header">
          <div class="trash-tabs" role="tablist">
            <button
              type="button"
              role="tab"
              aria-selected={trashTab === "projects"}
              class:active={trashTab === "projects"}
              onclick={() => (trashTab = "projects")}
            >
              {t("trash.projectsTab", { count: trashedList.length })}
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={trashTab === "references"}
              class:active={trashTab === "references"}
              onclick={() => (trashTab = "references")}
            >
              {t("trash.referencesTab", { count: projects.trash.references.length })}
            </button>
          </div>
          <label class="sort">
            <span>{t("trash.retentionLabel")}</span>
            <select
              value={projects.trash.retention_days ? "30" : "off"}
              onchange={(e) =>
                void updateTrashRetention(
                  (e.currentTarget as HTMLSelectElement).value === "30" ? 30 : null,
                )}
            >
              <option value="30">{t("trash.retention30")}</option>
              <option value="off">{t("trash.retentionOff")}</option>
            </select>
          </label>
        </div>
        {#if projects.trash.retention_days}
          <p class="muted retention-note">{t("trash.retentionNote")}</p>
        {/if}

        {#if trashTab === "projects"}
          {#if trashedList.length === 0}
            <p class="empty">{t("trash.projectsEmpty")}</p>
          {:else}
            <table>
              <thead>
                <tr>
                  <th>{t("projects.col.name")}</th>
                  <th>{t("projects.col.location")}</th>
                  <th></th>
                </tr>
              </thead>
              <tbody>
                {#each trashedList as project (project.path)}
                  <tr>
                    <td>
                      <strong>{project.name}</strong>
                      {#if !project.exists}<Badge>{t("projects.missing")}</Badge>{/if}
                    </td>
                    <td class="muted">{project.path}</td>
                    <td class="actions">
                      <Button onclick={() => void restoreFromTrash([project.path])}>
                        {t("trash.restore")}
                      </Button>
                      <Button onclick={() => askPermanentDelete(project)}>
                        {t("trash.deletePermanent")}
                      </Button>
                    </td>
                  </tr>
                {/each}
              </tbody>
            </table>
          {/if}
        {:else if projects.trash.references.length === 0}
          <p class="empty">{t("trash.referencesEmpty")}</p>
        {:else}
          <table>
            <thead>
              <tr>
                <th>{t("projects.col.name")}</th>
                <th></th>
              </tr>
            </thead>
            <tbody>
              {#each projects.trash.references as item (item.id)}
                <tr>
                  <td>
                    <strong>{item.title || item.key}</strong>
                    <span class="muted">({item.key})</span>
                  </td>
                  <td class="actions">
                    <Button onclick={() => void restoreReferenceFromTrash(item.id)}>
                      {t("trash.restore")}
                    </Button>
                    <Button onclick={() => void deleteReferencePermanently(item.id)}>
                      {t("trash.deletePermanent")}
                    </Button>
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
        {/if}
      {:else}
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
                      {:else if project.origin === "shared"}
                        <Badge>{t("projects.origin.shared")}</Badge>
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
                  <td class="muted location" title={project.path}>{project.path}</td>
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
        <div class="loc">
          <select bind:value={templateId}>
            {#each templates as item (item.id)}
              <option value={item.id}>{item.name}</option>
            {/each}
          </select>
          <Button onclick={() => void importLocalTemplate()}>{t("templates.importLocal")}</Button>
        </div>
      </label>
      {#if selectedTemplate?.preview}
        <pre class="tpl-preview">{selectedTemplate.preview}</pre>
      {/if}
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

{#if deleteConfirm}
  <Dialog title={t("trash.deleteTitle")} onclose={() => (deleteConfirm = null)}>
    <p>{t("trash.deleteMessage", { name: deleteConfirm.name })}</p>
    {#if deleteConfirm.exists}
      <label class="found-item">
        <input type="checkbox" bind:checked={deleteAlsoFolder} />
        <span>{t("trash.deleteAlsoFolder")}</span>
      </label>
    {/if}
    {#snippet actions()}
      <Button onclick={() => (deleteConfirm = null)}>{t("dialog.cancel")}</Button>
      <Button variant="primary" onclick={() => void confirmPermanentDelete()}>
        {t("trash.deletePermanent")}
      </Button>
    {/snippet}
  </Dialog>
{/if}

{#if vaultOpen}
  <CloudVaultDialog
    initialLink={vaultInitialLink}
    onclose={() => {
      vaultOpen = false;
      vaultInitialLink = "";
    }}
    onupdated={refreshVault}
  />
{/if}

{#if joinOpen}
  <Dialog title={t("share.joinTitle")} onclose={() => (joinOpen = false)}>
    <div class="new-form">
      <label>
        {t("share.inviteLink")}
        <input bind:value={joinLink} placeholder="tinteiro://join/..." />
      </label>
      <div class="loc">
        <span class="muted">{joinFolder || t("projects.chooseLocation")}</span>
        <Button onclick={chooseJoinFolder}>{t("projects.browse")}</Button>
      </div>
    </div>
    {#snippet actions()}
      <Button onclick={() => (joinOpen = false)}>{t("dialog.cancel")}</Button>
      <Button
        variant="primary"
        disabled={!parseInviteMeta(joinLink) || !joinFolder || joining}
        onclick={() => void confirmJoin()}
      >
        {joining ? t("share.syncing") : t("share.join")}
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
    gap: 8px;
    padding: 0 10px;
    background: var(--bg);
    border-bottom: 1px solid var(--border);
  }

  .brand {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    user-select: none;
  }

  .brand-name {
    font-size: 13px;
    font-weight: 600;
    letter-spacing: -0.01em;
    color: var(--text);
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
    height: 30px;
    padding: 0 10px;
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-muted);
    font: inherit;
    font-weight: 500;
    text-align: left;
    cursor: pointer;
    transition:
      background-color var(--ease),
      color var(--ease);
  }

  nav > button:not(:first-child):hover {
    background: var(--hover);
    color: var(--text);
  }

  nav > button.active {
    background: var(--accent-soft);
    color: var(--text);
    font-weight: 600;
  }

  nav > button.active:hover {
    background: var(--accent-soft);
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
    max-width: 380px;
    height: 32px;
    padding: 0 11px;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-sm);
    background: var(--editor);
    color: var(--text);
    font: inherit;
    box-shadow: var(--shadow-xs);
    transition:
      border-color var(--ease),
      box-shadow var(--ease);
  }

  .toolbar input[type="search"]:focus {
    border-color: var(--accent);
  }

  .sort {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--text-muted);
    font-size: 12px;
  }

  .sort select {
    height: 32px;
    padding: 0 8px;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-sm);
    background: var(--editor);
    color: var(--text);
    font: inherit;
    box-shadow: var(--shadow-xs);
    cursor: pointer;
  }

  .bulk-bar {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
    padding: 8px 12px;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--panel);
    box-shadow: var(--shadow-xs);
    font-size: 13px;
  }

  table {
    width: 100%;
    border-collapse: collapse;
  }

  th,
  td {
    padding: 10px 10px;
    border-bottom: 1px solid var(--border);
    text-align: left;
    vertical-align: middle;
  }

  th {
    color: var(--text-muted);
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }

  tbody tr {
    transition: background-color var(--ease);
  }

  tbody tr:hover {
    background: var(--hover);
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

  /* The path takes what is left, so the row actions stay on screen. */
  .location {
    width: 100%;
    max-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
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
    max-width: 400px;
    padding: 28px 24px;
    border: 1px dashed var(--border-strong);
    border-radius: var(--radius-lg);
    background: var(--bg-subtle);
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

  .trash-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 12px;
  }

  .trash-tabs {
    display: flex;
    gap: 6px;
  }

  .trash-tabs button {
    height: 30px;
    padding: 0 12px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--panel);
    color: var(--text-muted);
    font: inherit;
    cursor: pointer;
  }

  .trash-tabs button.active {
    background: var(--accent-soft);
    color: var(--text);
    font-weight: 600;
  }

  .retention-note {
    margin: 0;
  }

  .tpl-preview {
    margin: 0;
    padding: 8px;
    max-height: 120px;
    overflow: auto;
    border: 1px solid var(--border);
    border-radius: 4px;
    background: var(--bg);
    color: var(--text-muted);
    font-family: var(--mono);
    font-size: 11px;
    white-space: pre-wrap;
  }
</style>
