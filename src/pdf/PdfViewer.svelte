<script lang="ts">
  import { tick, untrack } from "svelte";
  import type { PDFPageProxy, RenderTask } from "pdfjs-dist";
  import { t } from "../i18n/index.svelte";
  import { layout, setZoom } from "../state/layout.svelte";
  import { pdf } from "../state/pdf.svelte";
  import IconButton from "../ui/IconButton.svelte";
  import { capture, PAGE_GAP, restore, scaleFor, stack, visible, type Position } from "./position";

  const PRESETS = [0.5, 0.75, 1, 1.25, 1.5, 2, 3, 4];

  let box: HTMLElement;
  let boxWidth = $state(0);
  let boxHeight = $state(0);
  let scrollTop = $state(0);
  let generation = $state(0);
  let pages = $state.raw<PDFPageProxy[]>([]);
  let sizes = $state.raw<{ width: number; height: number }[]>([]);
  let elements: HTMLElement[] = [];
  /** Where the reader is, kept up to date so any change of layout can put them back. */
  let anchor: Position = { page: 0, offset: 0 };
  const drawing: ({ key: string; task: RenderTask; done: Promise<void> } | undefined)[] = [];
  const drawn: (string | undefined)[] = [];

  const scale = $derived(
    sizes[0] ? scaleFor(layout.zoom, sizes[0], { width: boxWidth, height: boxHeight }) : 1,
  );
  const heights = $derived(sizes.map((size) => size.height * scale));
  const tops = $derived(stack(heights));
  const current = $derived(sizes.length ? capture(tops, heights, scrollTop).page + 1 : 0);

  // A new document: read its page sizes, keep the old canvases on screen, and draw over them.
  $effect(() => {
    const doc = pdf.doc;
    if (!doc) return;
    const started = performance.now();
    void (async () => {
      const loaded = await Promise.all(
        Array.from({ length: doc.numPages }, (_, index) => doc.getPage(index + 1)),
      );
      if (doc !== pdf.doc) return;
      generation++;
      pages = loaded;
      sizes = loaded.map((page) => {
        const [x0 = 0, y0 = 0, x1 = 0, y1 = 0] = page.view;
        return { width: x1 - x0, height: y1 - y0 };
      });
      await tick();
      await show();
      performance.measure("pdf-swap", { start: started });
    })();
  });

  // Whatever changes the page sizes (a new document, zoom, a resize) keeps the reader in place.
  $effect(() => {
    void [tops, heights];
    void tick().then(() => (box.scrollTop = restore(tops, heights, anchor)));
  });

  $effect(() => {
    void [tops, generation, scrollTop, boxHeight];
    void show();
  });

  $effect(() => {
    const wheel = (event: WheelEvent) => {
      if (!event.ctrlKey) return;
      event.preventDefault();
      zoomBy(event.deltaY < 0 ? 1.1 : 1 / 1.1);
    };
    box.addEventListener("wheel", wheel, { passive: false });
    return () => box.removeEventListener("wheel", wheel);
  });

  function zoomBy(factor: number): void {
    setZoom(scale * factor);
  }

  /** Draws the pages near the viewport and frees the rest. */
  function show(): Promise<unknown> {
    return untrack(() => {
      const range = visible(tops, heights, scrollTop, scrollTop + boxHeight);
      const jobs: Promise<void>[] = [];
      for (let index = 0; index < pages.length; index++) {
        if (range && index >= range[0] && index <= range[1]) jobs.push(draw(index));
        else free(index);
      }
      return Promise.all(jobs);
    });
  }

  function free(index: number): void {
    drawing[index]?.task.cancel();
    drawing[index] = drawn[index] = undefined;
    elements[index]?.replaceChildren();
  }

  function draw(index: number): Promise<void> {
    const key = `${generation}:${scale}`;
    const page = pages[index];
    if (!page || drawn[index] === key) return Promise.resolve();
    const running = drawing[index];
    if (running?.key === key) return running.done;
    running?.task.cancel();
    const ratio = window.devicePixelRatio || 1;
    const viewport = page.getViewport({ scale: scale * ratio });
    const canvas = document.createElement("canvas");
    canvas.width = Math.floor(viewport.width);
    canvas.height = Math.floor(viewport.height);
    const task = page.render({ canvas, viewport });
    const done = task.promise.then(
      () => {
        // The old canvas stays until this one is ready, so the page never goes blank.
        elements[index]?.replaceChildren(canvas);
        drawn[index] = key;
        drawing[index] = undefined;
      },
      () => undefined, // Cancelled by a newer draw or by freeing the page.
    );
    drawing[index] = { key, task, done };
    return done;
  }

  function onscroll(): void {
    scrollTop = box.scrollTop;
    anchor = capture(tops, heights, scrollTop);
  }

  function goTo(event: Event): void {
    const input = event.currentTarget as HTMLInputElement;
    const page = Math.min(sizes.length, Math.max(1, Math.round(Number(input.value)) || current));
    box.scrollTop = (tops[page - 1] ?? 0) - PAGE_GAP;
    input.value = String(page);
  }

  function choose(event: Event): void {
    const value = (event.currentTarget as HTMLSelectElement).value;
    setZoom(value === "width" || value === "page" ? value : Number(value));
  }
</script>

<div class="viewer">
  <div class="toolbar">
    <label>
      <span class="sr">{t("pdf.page")}</span>
      <input value={current} onchange={goTo} inputmode="numeric" size="3" />
    </label>
    <span>/ {sizes.length}</span>
    <span class="grow"></span>
    <IconButton icon="zoomOut" label={t("pdf.zoomOut")} onclick={() => zoomBy(1 / 1.25)} />
    <select aria-label={t("pdf.zoom")} value={layout.zoom} onchange={choose}>
      <option value="width">{t("pdf.fitWidth")}</option>
      <option value="page">{t("pdf.fitPage")}</option>
      {#if typeof layout.zoom === "number" && !PRESETS.includes(layout.zoom)}
        <option value={layout.zoom}>{Math.round(layout.zoom * 100)} %</option>
      {/if}
      {#each PRESETS as preset (preset)}
        <option value={preset}>{Math.round(preset * 100)} %</option>
      {/each}
    </select>
    <IconButton icon="zoomIn" label={t("pdf.zoomIn")} onclick={() => zoomBy(1.25)} />
    <IconButton
      icon="contrast"
      label={t("pdf.dim")}
      active={layout.dim}
      onclick={() => (layout.dim = !layout.dim)}
    />
  </div>
  <div
    class="scroll"
    class:dim={layout.dim}
    bind:this={box}
    bind:clientWidth={boxWidth}
    bind:clientHeight={boxHeight}
    {onscroll}
  >
    <div class="pages">
      {#each sizes as size, index (index)}
        <div
          class="page"
          bind:this={elements[index]}
          style:width="{size.width * scale}px"
          style:height="{size.height * scale}px"
        ></div>
      {/each}
    </div>
  </div>
</div>

<style>
  .viewer {
    display: grid;
    grid-template-rows: 36px 1fr;
    height: 100%;
    min-height: 0;
  }

  .toolbar {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 0 8px;
    border-bottom: 1px solid var(--border);
    color: var(--text-muted);
  }

  .grow {
    flex: 1;
  }

  input,
  select {
    height: 24px;
    border: 1px solid var(--border);
    border-radius: 4px;
    background: var(--editor);
    color: var(--text);
    font: inherit;
  }

  input {
    width: 36px;
    text-align: center;
  }

  .sr {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }

  .scroll {
    overflow: auto;
    /* A scrollbar that appears after the fit was computed would make the pages overflow. */
    scrollbar-gutter: stable;
    background: var(--panel);
  }

  .pages {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
    box-sizing: border-box;
    min-width: max-content;
    padding: 24px;
  }

  /* A page is white on paper in both themes; dimming is the reader's choice. */
  .page {
    flex: none;
    background: #fff;
    box-shadow: 0 1px 4px rgb(0 0 0 / 0.25);
  }

  .page :global(canvas) {
    display: block;
    width: 100%;
    height: 100%;
  }

  .dim .page {
    filter: brightness(0.8);
  }
</style>
