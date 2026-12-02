<script lang="ts">
  import { t } from "../i18n/index.svelte";
  import { layout, loadLayout, saveLayout, setSidebar, setSplit } from "../state/layout.svelte";
  import { closeProject, session } from "../state/session.svelte";
  import AppMenu from "../ui/AppMenu.svelte";
  import Badge from "../ui/Badge.svelte";
  import IconButton from "../ui/IconButton.svelte";
  import Splitter from "../ui/Splitter.svelte";
  import EditorPane from "../editor/EditorPane.svelte";
  import FileTree from "./FileTree.svelte";

  // Rendered only while a project is open, so the snapshot is always there.
  const project = $derived(session.project!);

  let body: HTMLElement;
  let work: HTMLElement;

  $effect(() => loadLayout(project.id));
  $effect(() => saveLayout(project.id));
</script>

<div class="screen">
  <header>
    <AppMenu />
    <IconButton icon="home" label={t("topbar.home")} onclick={closeProject} />
    <div class="title">
      <strong>{project.name}</strong>
      {#if project.main_file}<Badge>{project.main_file}</Badge>{/if}
    </div>
  </header>
  <div class="body" bind:this={body} style:grid-template-columns="44px {layout.sidebar}px 4px 1fr">
    <nav><IconButton icon="files" label={t("tree.title")} active /></nav>
    <aside><FileTree /></aside>
    <Splitter
      label={t("splitter.sidebar")}
      onmove={(x) => setSidebar(x - body.getBoundingClientRect().left - 44)}
    />
    <div
      class="work"
      bind:this={work}
      style:grid-template-columns="{layout.split}fr 4px {1 - layout.split}fr"
    >
      <EditorPane />
      <Splitter
        label={t("splitter.pdf")}
        onmove={(x) => {
          const box = work.getBoundingClientRect();
          setSplit((x - box.left) / box.width);
        }}
      />
      <section class="pdf">{t("pdf.empty")}</section>
    </div>
  </div>
</div>

<style>
  .screen {
    display: grid;
    grid-template-rows: 40px 1fr;
    height: 100vh;
  }

  header {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 0 8px;
    background: var(--bg);
    border-bottom: 1px solid var(--border);
  }

  .title {
    display: flex;
    flex: 1;
    align-items: center;
    justify-content: center;
    gap: 8px;
  }

  .body,
  .work {
    display: grid;
    min-height: 0;
    min-width: 0;
  }

  nav {
    display: flex;
    flex-direction: column;
    align-items: center;
    padding-top: 8px;
    background: var(--bg);
  }

  aside {
    display: flex;
    flex-direction: column;
    min-height: 0;
    background: var(--panel);
  }

  .pdf {
    display: grid;
    place-content: center;
    color: var(--text-faint);
  }

  .pdf {
    background: var(--panel);
  }
</style>
