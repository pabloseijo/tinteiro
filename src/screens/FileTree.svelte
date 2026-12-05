<script lang="ts">
  import { open } from "@tauri-apps/plugin-dialog";
  import type { RelPath } from "../ipc/bindings/RelPath";
  import type { TreeEntry } from "../ipc/bindings/TreeEntry";
  import { importFiles } from "../ipc/files";
  import { openBuffer } from "../state/editor.svelte";
  import { showError } from "../state/feedback.svelte";
  import { t } from "../i18n/index.svelte";
  import {
    expanded,
    moveEntry,
    newFile,
    newFolder,
    reloadTree,
    renameEntry,
    session,
    setMainFile,
    trashEntry,
  } from "../state/session.svelte";
  import Icon, { type IconName } from "../ui/Icon.svelte";
  import IconButton from "../ui/IconButton.svelte";
  import Menu, { type MenuItem } from "../ui/Menu.svelte";

  let menu = $state<{ x: number; y: number; items: MenuItem[] } | null>(null);
  let dragging: RelPath | null = null;
  /** The folder a drag is over; an empty string is the project root. */
  let over = $state<string | null>(null);

  const tree = $derived(session.project?.tree ?? []);
  const mainFile = $derived(session.project?.main_file ?? null);

  function find(entries: TreeEntry[], path: RelPath): TreeEntry | undefined {
    for (const entry of entries) {
      if (entry.path === path) return entry;
      const inside = entry.is_dir ? find(entry.children, path) : undefined;
      if (inside) return inside;
    }
    return undefined;
  }

  /** New files go into the selected folder, or next to the selected file. */
  function targetFolder(): RelPath | null {
    const selected = session.selected && find(tree, session.selected);
    if (!selected) return null;
    if (selected.is_dir) return selected.path;
    return selected.path.includes("/")
      ? selected.path.slice(0, selected.path.lastIndexOf("/"))
      : null;
  }

  function iconFor(entry: TreeEntry): IconName {
    if (entry.is_dir) return expanded.has(entry.path) ? "folderOpen" : "folder";
    switch (entry.kind) {
      case "tex":
        return "fileText";
      case "bib":
        return "book";
      case "style":
      case "bibstyle":
        return "palette";
      case "image":
        return "image";
      default:
        return "file";
    }
  }

  function select(entry: TreeEntry) {
    session.selected = entry.path;
    if (!entry.is_dir) {
      void openBuffer(entry);
      return;
    }
    if (expanded.has(entry.path)) expanded.delete(entry.path);
    else expanded.add(entry.path);
  }

  async function uploadTo(folder: RelPath | null) {
    const project = session.project;
    if (!project) return;
    try {
      const picked = await open({ multiple: true });
      if (!picked) return;
      const list = Array.isArray(picked) ? picked : [picked];
      if (!list.length) return;
      await importFiles(project.id, folder, list);
      if (folder) expanded.add(folder);
      await reloadTree();
    } catch (error) {
      showError(error);
    }
  }

  function showMenu(event: MouseEvent, entry: TreeEntry | null) {
    event.preventDefault();
    event.stopPropagation();
    const here = entry?.is_dir ? entry.path : null;
    const items: MenuItem[] = [];
    if (!entry || entry.is_dir) {
      items.push(
        { label: t("tree.newFile"), icon: "filePlus", onclick: () => newFile(here) },
        { label: t("tree.newFolder"), icon: "folderPlus", onclick: () => newFolder(here) },
        { label: t("tree.upload"), icon: "upload", onclick: () => void uploadTo(here) },
      );
    }
    if (entry) {
      if (items.length > 0) items.push("separator");
      if (entry.kind === "tex") {
        items.push({
          label: t("tree.setMain"),
          icon: "star",
          onclick: () => setMainFile(entry.path),
        });
      }
      items.push(
        { label: t("tree.rename"), icon: "pencil", onclick: () => renameEntry(entry) },
        { label: t("tree.trash"), icon: "trash", onclick: () => trashEntry(entry) },
      );
    }
    menu = { x: event.clientX, y: event.clientY, items };
  }

  /** Dropping on a file means dropping into the folder that holds it. */
  function dropFolder(entry: TreeEntry): RelPath | null {
    if (entry.is_dir) return entry.path;
    return entry.path.includes("/") ? entry.path.slice(0, entry.path.lastIndexOf("/")) : null;
  }

  function drop(event: DragEvent, folder: RelPath | null) {
    event.preventDefault();
    event.stopPropagation();
    over = null;
    const inside = folder === dragging || folder?.startsWith(`${dragging}/`);
    if (dragging && !inside) moveEntry(dragging, folder);
    dragging = null;
  }

  function dragOver(event: DragEvent, folder: RelPath | null) {
    event.preventDefault();
    event.stopPropagation();
    over = folder ?? "";
  }
</script>

{#snippet row(entry: TreeEntry, depth: number)}
  <li
    role="treeitem"
    aria-selected={session.selected === entry.path}
    aria-expanded={entry.is_dir ? expanded.has(entry.path) : undefined}
  >
    <button
      type="button"
      class="row"
      class:selected={session.selected === entry.path}
      class:target={entry.is_dir && over === entry.path}
      style:padding-left="{8 + depth * 14}px"
      draggable="true"
      ondragstart={() => (dragging = entry.path)}
      ondragend={() => {
        over = null;
        dragging = null;
      }}
      ondragover={(event) => dragOver(event, dropFolder(entry))}
      ondrop={(event) => drop(event, dropFolder(entry))}
      onclick={() => select(entry)}
      oncontextmenu={(event) => showMenu(event, entry)}
    >
      <span class="chevron">
        {#if entry.is_dir}<Icon
            name={expanded.has(entry.path) ? "chevronDown" : "chevronRight"}
            size={12}
          />{/if}
      </span>
      <Icon name={iconFor(entry)} />
      <span class="name">{entry.name}</span>
      {#if entry.path === mainFile}<span class="main" title={t("tree.main")}>
          <Icon name="star" size={12} />
        </span>{/if}
    </button>
    {#if entry.is_dir && expanded.has(entry.path)}
      <ul role="group">
        {#each entry.children as child (child.path)}
          {@render row(child, depth + 1)}
        {/each}
      </ul>
    {/if}
  </li>
{/snippet}

<div class="head">
  <span>{t("tree.title")}</span>
  <span>
    <IconButton icon="filePlus" label={t("tree.newFile")} onclick={() => newFile(targetFolder())} />
    <IconButton
      icon="folderPlus"
      label={t("tree.newFolder")}
      onclick={() => newFolder(targetFolder())}
    />
    <IconButton
      icon="upload"
      label={t("tree.upload")}
      onclick={() => void uploadTo(targetFolder())}
    />
  </span>
</div>
<ul
  role="tree"
  class="tree"
  class:target={over === ""}
  ondragover={(event) => dragOver(event, null)}
  ondrop={(event) => drop(event, null)}
  oncontextmenu={(event) => showMenu(event, null)}
>
  {#each tree as entry (entry.path)}
    {@render row(entry, 0)}
  {:else}
    <li class="empty">{t("tree.empty")}</li>
  {/each}
</ul>
{#if menu}
  <Menu {...menu} onclose={() => (menu = null)} />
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
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .tree {
    flex: 1;
    overflow: auto;
  }

  .tree.target {
    background: var(--accent-soft);
  }

  .row {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    height: 26px;
    padding-right: 8px;
    border: 0;
    background: transparent;
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  .row:hover,
  .target {
    background: var(--accent-soft);
  }

  .selected {
    background: var(--selection);
  }

  .chevron {
    display: grid;
    place-items: center;
    width: 12px;
    color: var(--text-muted);
  }

  .name {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .main {
    color: var(--accent);
  }

  .empty {
    padding: 12px;
    color: var(--text-faint);
  }
</style>
