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
  import LogPanel from "../compile/LogPanel.svelte";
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
  let logChoice = $state<boolean | null>(null);
  const logsOpen = $derived(logChoice ?? build.state === "failed");
  const errors = $derived(build.diagnostics.filter(({ severity }) => severity === "error").length);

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

  $effect(() => {
    if (build.state === "running") logChoice = null;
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
    <button
      type="button"
      class="logs"
      aria-pressed={logsOpen}
      onclick={() => (logChoice = !logsOpen)}
    >
      {t("compile.logs")}
      {#if errors}
        <span class="error-badge" aria-label={t("compile.errorCount", { count: errors })}>
          {errors}
        </span>
      {/if}
    </button>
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
        <div class="preview" class:covered={logsOpen} inert={logsOpen}>
          {#if pdf.current}<PdfViewer />{:else}<p>{t("pdf.empty")}</p>{/if}
        </div>
        {#if logsOpen}
          <div class="log-panel"><LogPanel /></div>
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

  .preview {
    height: 100%;
  }
  .covered {
    visibility: hidden;
  }

  .log-panel {
    position: absolute;
    inset: 0;
  }

  .logs {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 28px;
    padding: 0 8px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--editor);
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }

  .logs[aria-pressed="true"] {
    background: var(--accent-soft);
  }
  .error-badge {
    border-radius: 999px;
    padding: 0 5px;
    color: var(--error);
    background: color-mix(in srgb, var(--error) 14%, var(--editor));
    font-weight: 700;
    font-variant-numeric: tabular-nums;
  }

  .result {
    color: var(--text-muted);
    font-size: 12px;
  }
</style>
