<script lang="ts">
  import {
    GlobalWorkerOptions,
    getDocument,
    type PDFDocumentProxy,
    type RenderTask,
  } from "pdfjs-dist";
  import workerUrl from "pdfjs-dist/build/pdf.worker.min.mjs?url";
  import { t } from "../i18n/index.svelte";
  import { showError } from "../state/feedback.svelte";
  import { pdf } from "../state/pdf.svelte";
  import Button from "../ui/Button.svelte";

  GlobalWorkerOptions.workerSrc = workerUrl;

  let {
    versionLabel,
    historicalBytes,
    onclose,
  }: { versionLabel: string; historicalBytes: ArrayBuffer; onclose: () => void } = $props();

  let element: HTMLDialogElement;
  let oldCanvas = $state<HTMLCanvasElement>();
  let currentCanvas = $state<HTMLCanvasElement>();
  let oldDoc = $state.raw<PDFDocumentProxy | null>(null);
  let page = $state(1);
  let oldTask: RenderTask | null = null;
  let currentTask: RenderTask | null = null;

  const currentDoc = $derived(pdf.current?.doc ?? null);
  const maxPages = $derived(Math.max(oldDoc?.numPages ?? 0, currentDoc?.numPages ?? 0, 1));

  $effect(() => {
    element.showModal();
  });

  $effect(() => {
    let cancelled = false;
    let loaded: PDFDocumentProxy | null = null;
    void getDocument({ data: new Uint8Array(historicalBytes) })
      .promise.then((doc) => {
        if (cancelled) {
          void doc.destroy();
          return;
        }
        loaded = doc;
        oldDoc = doc;
      })
      .catch((error: unknown) => {
        if (!cancelled) showError(error);
      });
    return () => {
      cancelled = true;
      oldTask?.cancel();
      currentTask?.cancel();
      void loaded?.destroy();
    };
  });

  async function renderPage(
    doc: PDFDocumentProxy | null,
    canvas: HTMLCanvasElement | undefined,
    num: number,
    slot: "old" | "current",
  ): Promise<void> {
    if (slot === "old") {
      oldTask?.cancel();
      oldTask = null;
    } else {
      currentTask?.cancel();
      currentTask = null;
    }
    if (!canvas) return;
    if (!doc || num < 1 || num > doc.numPages) {
      canvas.width = 0;
      canvas.height = 0;
      return;
    }
    const p = await doc.getPage(num);
    const viewport = p.getViewport({ scale: 1.1 * (window.devicePixelRatio || 1) });
    canvas.width = Math.floor(viewport.width);
    canvas.height = Math.floor(viewport.height);
    const task = p.render({ canvas, viewport });
    if (slot === "old") oldTask = task;
    else currentTask = task;
    await task.promise.catch(() => undefined);
  }

  $effect(() => {
    const p = page;
    void renderPage(oldDoc, oldCanvas, p, "old");
    void renderPage(currentDoc, currentCanvas, p, "current");
  });
</script>

<dialog bind:this={element} {onclose}>
  <div class="bar">
    <strong>{t("history.comparePdfTitle")}</strong>
    <div class="nav">
      <Button disabled={page <= 1} onclick={() => (page -= 1)}>‹</Button>
      <span>{page} / {maxPages}</span>
      <Button disabled={page >= maxPages} onclick={() => (page += 1)}>›</Button>
      <Button onclick={() => element.close()}>{t("cm.close")}</Button>
    </div>
  </div>
  <div class="grid">
    <div class="col">
      <div class="label">{versionLabel}</div>
      <div class="sheet"><canvas bind:this={oldCanvas}></canvas></div>
    </div>
    <div class="col">
      <div class="label">{t("history.currentPdf")}</div>
      <div class="sheet">
        {#if currentDoc}
          <canvas bind:this={currentCanvas}></canvas>
        {:else}
          <p class="empty">{t("pdf.empty")}</p>
        {/if}
      </div>
    </div>
  </div>
</dialog>

<style>
  dialog {
    width: min(92vw, 1200px);
    height: min(88vh, 860px);
    padding: 0;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--panel);
    color: var(--text);
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 0.45);
  }

  .bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 12px;
    background: var(--bg);
    border-bottom: 1px solid var(--border);
  }

  .nav {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
    height: calc(100% - 48px);
    padding: 8px;
    min-height: 0;
  }

  .col {
    display: flex;
    flex-direction: column;
    min-height: 0;
    border: 1px solid var(--border);
    border-radius: 6px;
    overflow: hidden;
  }

  .label {
    padding: 4px 8px;
    font-size: 12px;
    font-weight: 600;
    color: var(--text-muted);
    background: var(--bg);
    border-bottom: 1px solid var(--border);
  }

  .sheet {
    flex: 1;
    overflow: auto;
    padding: 12px;
    display: flex;
    justify-content: center;
    align-items: flex-start;
  }

  canvas {
    max-width: 100%;
    height: auto;
    background: #fff;
  }

  .empty {
    color: var(--text-faint);
  }
</style>
