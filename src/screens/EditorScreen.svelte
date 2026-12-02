<script lang="ts">
  import { t } from "../i18n/index.svelte";
  import { layout, loadLayout, saveLayout, setSidebar, setSplit } from "../state/layout.svelte";
  import {
    build,
    compileShortcut,
    recompile,
    startCompile,
    stopCompile,
  } from "../state/compile.svelte";
  import { closePdf, loadPdf, pdf } from "../state/pdf.svelte";
  import { closeProject, session } from "../state/session.svelte";
  import PdfViewer from "../pdf/PdfViewer.svelte";
  import AppMenu from "../ui/AppMenu.svelte";
  import Badge from "../ui/Badge.svelte";
  import Button from "../ui/Button.svelte";
  import IconButton from "../ui/IconButton.svelte";
  import Splitter from "../ui/Splitter.svelte";
  import EditorPane from "../editor/EditorPane.svelte";
  import FileTree from "./FileTree.svelte";

  // Rendered only while a project is open, so the snapshot is always there.
  const project = $derived(session.project!);
  const projectId = $derived(project.id);

  let body: HTMLElement;
  let work: HTMLElement;

  $effect(() => loadLayout(projectId));
  $effect(() => saveLayout(projectId));
  $effect(() => startCompile(projectId));
  $effect(() => {
    void projectId;
    return closePdf;
  });
  $effect(() => {
    if (build.state === "succeeded" && build.compile !== null)
      void loadPdf(projectId, build.compile);
  });

  const running = $derived(build.state === "running");
  const finished = $derived(
    build.state === "idle" || build.state === "running" ? null : build.state,
  );
  const seconds = $derived(
    build.elapsedMs === null ? "" : `${(build.elapsedMs / 1000).toFixed(1)} s`,
  );
</script>

<svelte:window onkeydown={compileShortcut} />

<div class="screen">
  <header>
    <AppMenu />
    <IconButton icon="home" label={t("topbar.home")} onclick={closeProject} />
    <div class="title">
      <strong>{project.name}</strong>
      {#if project.main_file}<Badge>{project.main_file}</Badge>{/if}
    </div>
    {#if finished}
      <span class="result {build.state}">{t(`compile.${finished}`)} {seconds}</span>
    {/if}
    {#if running}
      <Button onclick={stopCompile}>{t("compile.stop")}</Button>
    {:else}
      <Button variant="primary" onclick={recompile}>{t("compile.run")}</Button>
    {/if}
  </header>
  <div
    class="body"
    bind:this={body}
    style:grid-template-columns="44px {layout.sidebar}px 4px minmax(0, 1fr)"
  >
    <nav><IconButton icon="files" label={t("tree.title")} active /></nav>
    <aside><FileTree /></aside>
    <Splitter
      label={t("splitter.sidebar")}
      onmove={(x) => setSidebar(x - body.getBoundingClientRect().left - 44)}
    />
    <div
      class="work"
      bind:this={work}
      style:grid-template-columns="minmax(0, {layout.split}fr) 4px minmax(0, {1 - layout.split}fr)"
    >
      <EditorPane />
      <Splitter
        label={t("splitter.pdf")}
        onmove={(x) => {
          const box = work.getBoundingClientRect();
          setSplit((x - box.left) / box.width);
        }}
      />
      <section class="pdf">
        {#if pdf.current}<PdfViewer />{:else if build.state !== "failed"}<p>
            {t("pdf.empty")}
          </p>{/if}
        {#if build.state === "failed"}
          <ul>
            {#each build.diagnostics as item, index (index)}
              <li class={item.severity}>
                {#if item.file}<strong>{item.file}{item.line ? `:${item.line}` : ""}</strong>{/if}
                {item.message}
              </li>
            {/each}
          </ul>
        {/if}
      </section>
    </div>
  </div>
</div>

<style>
  .screen {
    display: grid;
    grid-template-rows: 40px minmax(0, 1fr);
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
    /* Without a zero minimum, a wide PDF would push the panes out of the window. */
    grid-template-rows: minmax(0, 1fr);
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
    position: relative;
    min-width: 0;
    min-height: 0;
    overflow: hidden;
    background: var(--panel);
    color: var(--text-faint);
  }

  p {
    margin: 24px;
    text-align: center;
  }

  /* Until the log panel (M8), a failed build's messages cover the PDF, which stays loaded. */
  ul {
    position: absolute;
    inset: 0;
    overflow: auto;
    background: var(--panel);
    margin: 0;
    padding: 8px 12px;
    list-style: none;
    color: var(--text);
  }

  li {
    padding: 4px 0;
    border-bottom: 1px solid var(--border);
  }

  li.error strong {
    color: var(--error);
  }

  .result {
    color: var(--text-muted);
    font-size: 12px;
  }
</style>
