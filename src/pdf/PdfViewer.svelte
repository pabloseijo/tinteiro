<script lang="ts">
  import { tick, untrack } from "svelte";
  import type { RenderTask } from "pdfjs-dist";
  import { t } from "../i18n/index.svelte";
  import { showError } from "../state/feedback.svelte";
  import { layout, setZoom } from "../state/layout.svelte";
  import { pdf } from "../state/pdf.svelte";
  import IconButton from "../ui/IconButton.svelte";
  import { capture, restore, scaleFor, stack, visible, type Position } from "./position";

  const PRESETS = [0.5, 0.75, 1, 1.25, 1.5, 2, 3, 4];

  let box: HTMLElement;
  let boxWidth = $state(0);
  let boxHeight = $state(0);
  let scrollTop = $state(0);
  let restoring = $state(false);
  let elements: HTMLElement[] = [];
  let anchor: Position = { page: 0, offset: 0 };
  let measured: number | undefined;
  const drawing: ({ key: string; task: RenderTask; done: Promise<void> } | undefined)[] = [];
  const drawn: (string | undefined)[] = [];

  const pages = $derived(pdf.current?.pages ?? []);
  const sizes = $derived(pages.map((page) => page.getViewport({ scale: 1 })));
  const scale = $derived(
    sizes[0] ? scaleFor(layout.zoom, sizes[0], { width: boxWidth, height: boxHeight }) : 1,
  );
  const heights = $derived(sizes.map((size) => size.height * scale));
  const tops = $derived(stack(heights));
  const current = $derived(sizes.length ? capture(tops, heights, scrollTop).page + 1 : 0);

  // The DOM must adopt the new geometry before reading back the browser's clamped scroll position.
  $effect(() => {
    const newTops = tops;
    const newHeights = heights;
    if (!boxHeight || !newTops.length) return;
    restoring = true;
    let active = true;
    void tick().then(() => {
      if (!active) return;
      box.scrollTop = restore(newTops, newHeights, anchor);
      recordScroll();
      restoring = false;
    });
    return () => (active = false);
  });

  $effect(() => {
    const preview = pdf.current;
    if (!preview || restoring || scale <= 0 || !boxHeight) return;
    const range = visible(tops, heights, scrollTop, scrollTop + boxHeight);
    const key = renderKey();
    const jobs = untrack(() => show(range, key));
    if (measured === preview.compile) return;

    const first = capture(tops, heights, scrollTop).page;
    let active = true;
    void jobs.then(() => {
      if (!active || drawn[first] !== key || measured === preview.compile) return;
      measured = preview.compile;
      performance.measure("pdf-swap", { start: preview.started });
    });
    return () => (active = false);
  });

  $effect(() => {
    const wheel = (event: WheelEvent) => {
      if (!event.ctrlKey) return;
      event.preventDefault();
      zoomBy(event.deltaY < 0 ? 1.1 : 1 / 1.1);
    };
    box.addEventListener("wheel", wheel, { passive: false });
    return () => {
      box.removeEventListener("wheel", wheel);
      for (let index = 0; index < drawing.length; index++) free(index);
    };
  });

  function zoomBy(factor: number): void {
    setZoom(scale * factor);
  }

  function renderKey(): string {
    return `${pdf.current?.compile}:${scale}`;
  }

  /** Draws the pages near the viewport and frees the rest, including any removed pages. */
  function show(range: [number, number] | null, key: string): Promise<void[]> {
    const jobs: Promise<void>[] = [];
    for (let index = 0; index < Math.max(pages.length, drawing.length, drawn.length); index++) {
      if (range && index >= range[0] && index <= range[1]) jobs.push(draw(index, key));
      else free(index);
    }
    drawing.length = drawn.length = pages.length;
    return Promise.all(jobs);
  }

  function cancelDraw(index: number): void {
    const task = drawing[index]?.task;
    drawing[index] = undefined;
    task?.cancel();
  }

  function free(index: number): void {
    cancelDraw(index);
    drawn[index] = undefined;
    elements[index]?.replaceChildren();
  }

  function draw(index: number, key: string): Promise<void> {
    const running = drawing[index];
    if (running?.key === key) return running.done;
    if (running) cancelDraw(index);
    const page = pages[index];
    if (!page || drawn[index] === key) return Promise.resolve();

    const viewport = page.getViewport({ scale: scale * (window.devicePixelRatio || 1) });
    const canvas = document.createElement("canvas");
    canvas.width = Math.max(1, Math.floor(viewport.width));
    canvas.height = Math.max(1, Math.floor(viewport.height));
    const task = page.render({ canvas, viewport });
    const done = task.promise.then(
      () => {
        if (drawing[index]?.task !== task) return;
        drawing[index] = undefined;
        if (key !== renderKey()) return;
        // The old canvas stays until its replacement is ready.
        elements[index]?.replaceChildren(canvas);
        drawn[index] = key;
      },
      (error: unknown) => {
        if (drawing[index]?.task !== task) return;
        drawing[index] = undefined;
        if (key === renderKey()) showError(error);
      },
    );
    drawing[index] = { key, task, done };
    return done;
  }

  function onscroll(): void {
    if (!restoring) recordScroll();
  }

  function recordScroll(): void {
    scrollTop = box.scrollTop;
    anchor = capture(tops, heights, scrollTop);
  }

  function goTo(event: Event): void {
    const input = event.currentTarget as HTMLInputElement;
    const page = Math.min(sizes.length, Math.max(1, Math.round(Number(input.value)) || current));
    box.scrollTop = Math.ceil(tops[page - 1] ?? 0);
    recordScroll();
    input.value = String(current);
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
