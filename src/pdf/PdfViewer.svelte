<script lang="ts">
  import { tick, untrack } from "svelte";
  import { save } from "@tauri-apps/plugin-dialog";
  import type { RenderTask } from "pdfjs-dist";
  import { t } from "../i18n/index.svelte";
  import type { PdfRect } from "../ipc/bindings/PdfRect";
  import { exportProjectPdf } from "../ipc/projects";
  import { showError } from "../state/feedback.svelte";
  import { layout, setZoom } from "../state/layout.svelte";
  import { pdf } from "../state/pdf.svelte";
  import { session } from "../state/session.svelte";
  import IconButton from "../ui/IconButton.svelte";
  import { capture, restore, scaleFor, stack, visible, type Position } from "./position";
  import { findPdfMatches, type PdfSearchMatch } from "./search";

  const PRESETS = [0.5, 0.75, 1, 1.25, 1.5, 2, 3, 4];
  let { onsource }: { onsource: (page: number, x: number, y: number) => void } = $props();

  let box: HTMLElement;
  let boxWidth = $state(0);
  let boxHeight = $state(0);
  let scrollTop = $state(0);
  let restoring = $state(false);
  let elements = $state<(HTMLElement | undefined)[]>([]);
  let anchor: Position = { page: 0, offset: 0 };
  let measured: number | undefined;
  let highlight = $state<{ compile: number; regions: PdfRect[] }>();
  let searchOpen = $state(false);
  let twoPage = $state(false);
  let rotation = $state(0);
  let searchQuery = $state("");
  let searchMatches = $state<PdfSearchMatch[]>([]);
  let searchIndex = $state(0);
  let searchInput = $state<HTMLInputElement>();
  let cachedTextCompile: number | undefined;
  let cachedPageTexts: string[] = [];
  let searchToken = 0;
  const drawing: ({ key: string; task: RenderTask; done: Promise<void> } | undefined)[] = [];
  const drawn: (string | undefined)[] = [];

  const pages = $derived(pdf.current?.pages ?? []);
  const sizes = $derived(pages.map((page) => page.getViewport({ scale: 1, rotation })));
  const scale = $derived(
    sizes[0]
      ? scaleFor(layout.zoom, sizes[0], {
          width: twoPage && layout.zoom === "width" ? Math.max(120, (boxWidth - 24) / 2) : boxWidth,
          height: boxHeight,
        })
      : 1,
  );
  const heights = $derived(sizes.map((size) => size.height * scale));
  const tops = $derived.by(() => {
    if (!twoPage) return stack(heights);
    const rowHeights: number[] = [];
    for (let i = 0; i < heights.length; i += 2) {
      rowHeights.push(Math.max(heights[i] ?? 0, heights[i + 1] ?? 0));
    }
    const rowTops = stack(rowHeights);
    return heights.map((_, i) => rowTops[Math.floor(i / 2)] ?? 0);
  });
  const current = $derived(sizes.length ? capture(tops, heights, scrollTop).page + 1 : 0);
  const marks = $derived.by(() => {
    const groups: Record<number, NonNullable<ReturnType<typeof viewportRect>>[]> = {};
    if (!highlight || highlight.compile !== pdf.current?.compile) return groups;
    for (const rect of highlight.regions) {
      const mark = viewportRect(rect);
      if (!mark) continue;
      (groups[rect.page] ??= []).push(mark);
    }
    return groups;
  });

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

  async function ensurePageTexts(): Promise<string[]> {
    const preview = pdf.current;
    if (!preview) return [];
    if (cachedTextCompile === preview.compile && cachedPageTexts.length === preview.pages.length) {
      return cachedPageTexts;
    }
    const texts: string[] = [];
    for (const page of preview.pages) {
      const tc = await page.getTextContent();
      const line = tc.items.map((item) => ("str" in item ? item.str : "")).join(" ");
      texts.push(line);
    }
    if (pdf.current?.compile === preview.compile) {
      cachedTextCompile = preview.compile;
      cachedPageTexts = texts;
    }
    return texts;
  }

  function jumpToPage(pageNumber: number): void {
    const idx = Math.min(tops.length - 1, Math.max(0, pageNumber - 1));
    if (tops[idx] === undefined) return;
    anchor = { page: idx, offset: 0 };
    box.scrollTop = tops[idx];
    recordScroll();
  }

  async function runPdfSearch(): Promise<void> {
    const token = ++searchToken;
    const q = searchQuery.trim();
    if (!q) {
      searchMatches = [];
      searchIndex = 0;
      return;
    }
    const texts = await ensurePageTexts();
    if (token !== searchToken) return;
    const found = findPdfMatches(texts, q);
    searchMatches = found;
    searchIndex = 0;
    if (found[0]) jumpToPage(found[0].page);
  }

  function stepMatch(delta: number): void {
    if (!searchMatches.length) return;
    searchIndex = (searchIndex + delta + searchMatches.length) % searchMatches.length;
    const target = searchMatches[searchIndex];
    if (target) jumpToPage(target.page);
  }

  function toggleSearch(): void {
    searchOpen = !searchOpen;
    if (searchOpen) {
      void tick().then(() => searchInput?.focus());
    } else {
      searchQuery = "";
      searchMatches = [];
      searchIndex = 0;
    }
  }

  function renderKey(): string {
    return `${pdf.current?.compile}:${scale}:${rotation}`;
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

    const viewport = page.getViewport({
      scale: scale * (window.devicePixelRatio || 1),
      rotation,
    });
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

  function viewportRect(rect: PdfRect) {
    const page = pages[rect.page - 1];
    if (!page || scale <= 0) return null;
    const top = page.view[3] ?? 0;
    const viewport = page.getViewport({ scale, rotation });
    const [x1, y1] = viewport.convertToViewportPoint(rect.x, top - rect.y);
    const [x2, y2] = viewport.convertToViewportPoint(
      rect.x + rect.width,
      top - rect.y - rect.height,
    );
    if (x1 === undefined || y1 === undefined || x2 === undefined || y2 === undefined) return null;
    const left = Math.max(0, Math.min(x1, x2));
    const upper = Math.max(0, Math.min(y1, y2));
    const width = Math.min(viewport.width, Math.max(x1, x2)) - left;
    const height = Math.min(viewport.height, Math.max(y1, y2)) - upper;
    if (width <= 0 || height <= 0) return null;
    return { left, top: upper, width, height };
  }

  export function jumpTo(regions: PdfRect[], compile: number): boolean {
    const here = regions.find((rect) => rect.page === current && viewportRect(rect));
    const target = here ?? regions.find(viewportRect);
    const rect = target && viewportRect(target);
    if (!target || !rect || pdf.current?.compile !== compile) return false;
    highlight = { compile, regions };
    const top = tops[target.page - 1] ?? 0;
    box.scrollTop = Math.max(top, top + rect.top + rect.height / 2 - boxHeight / 2);
    const element = elements[target.page - 1]?.parentElement;
    if (element) {
      const offset = element.getBoundingClientRect().left - box.getBoundingClientRect().left;
      if (offset + rect.left < 0 || offset + rect.left + rect.width > boxWidth)
        box.scrollLeft += offset + rect.left + rect.width / 2 - boxWidth / 2;
    }
    recordScroll();
    return true;
  }

  function sourceAt(index: number, clientX: number, clientY: number): void {
    const page = pages[index];
    const element = elements[index];
    if (!page || !element || drawn[index] !== renderKey()) return;
    const box = element.getBoundingClientRect();
    const viewport = page.getViewport({ scale, rotation });
    const [x, y] = viewport.convertToPdfPoint(clientX - box.left, clientY - box.top);
    if (x !== undefined && y !== undefined) onsource(index + 1, x, (page.view[3] ?? 0) - y);
  }

  export function sourceAtCenter(): void {
    const area = box.getBoundingClientRect();
    const x = area.left + boxWidth / 2;
    const y = area.top + boxHeight / 2;
    const index = capture(tops, heights, scrollTop + boxHeight / 2).page;
    const page = elements[index]?.getBoundingClientRect();
    if (page)
      sourceAt(
        index,
        Math.min(page.right, Math.max(page.left, x)),
        Math.min(page.bottom, Math.max(page.top, y)),
      );
  }
  export function zoomIn(): void {
    zoomBy(1.25);
  }

  export function zoomOut(): void {
    zoomBy(1 / 1.25);
  }

  export function rotatePage(): void {
    rotation = (rotation + 90) % 360;
  }

  export function toggleTwoPage(): void {
    twoPage = !twoPage;
  }

  export function openSearch(): void {
    if (!searchOpen) toggleSearch();
    else searchInput?.focus();
  }

  function onwheel(event: WheelEvent): void {
    if (!(event.ctrlKey || event.metaKey) || event.deltaY === 0) return;
    event.preventDefault();
    zoomBy(event.deltaY < 0 ? 1.15 : 1 / 1.15);
  }

  async function downloadPdf(): Promise<void> {
    const project = session.project;
    if (!project) return;
    try {
      const dest = await save({
        defaultPath: `${project.name}.pdf`,
        filters: [{ name: "PDF", extensions: ["pdf"] }],
      });
      if (dest) await exportProjectPdf(project.root, dest);
    } catch (error) {
      showError(error);
    }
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
    <IconButton icon="search" label={t("pdf.search")} active={searchOpen} onclick={toggleSearch} />
    <IconButton
      icon="book"
      label={t("pdf.twoPage")}
      active={twoPage}
      onclick={() => (twoPage = !twoPage)}
    />
    <IconButton
      icon="rotate"
      label={t("pdf.rotate")}
      active={rotation !== 0}
      onclick={() => (rotation = (rotation + 90) % 360)}
    />
    <IconButton
      icon="contrast"
      label={t("pdf.dim")}
      active={layout.dim}
      onclick={() => (layout.dim = !layout.dim)}
    />
    <IconButton
      icon="download"
      label={t("archive.downloadPdf")}
      onclick={() => void downloadPdf()}
    />
  </div>
  {#if searchOpen}
    <div class="pdf-search" role="search">
      <input
        bind:this={searchInput}
        type="search"
        class="pdf-search-input"
        placeholder={t("pdf.searchPlaceholder")}
        bind:value={searchQuery}
        oninput={() => void runPdfSearch()}
        onkeydown={(e) => {
          if (e.key === "Enter") stepMatch(e.shiftKey ? -1 : 1);
          else if (e.key === "Escape") toggleSearch();
        }}
      />
      <span class="pdf-search-count">
        {searchMatches.length ? `${searchIndex + 1} / ${searchMatches.length}` : "0 / 0"}
      </span>
      <button
        type="button"
        class="pdf-search-btn"
        title={t("pdf.prevMatch")}
        disabled={!searchMatches.length}
        onclick={() => stepMatch(-1)}
      >
        ‹
      </button>
      <button
        type="button"
        class="pdf-search-btn"
        title={t("pdf.nextMatch")}
        disabled={!searchMatches.length}
        onclick={() => stepMatch(1)}
      >
        ›
      </button>
      <IconButton icon="x" label={t("cm.close")} onclick={toggleSearch} />
    </div>
  {/if}
  <div
    class="scroll"
    class:dim={layout.dim}
    bind:this={box}
    bind:clientWidth={boxWidth}
    bind:clientHeight={boxHeight}
    {onscroll}
    {onwheel}
  >
    <div class="pages" class:spread={twoPage}>
      {#each sizes as size, index (index)}
        <div
          class="page"
          role="presentation"
          ondblclick={(event) => sourceAt(index, event.clientX, event.clientY)}
          style:width="{size.width * scale}px"
          style:height="{size.height * scale}px"
        >
          <div class="canvas" bind:this={elements[index]}></div>
          {#each marks[index + 1] ?? [] as mark (mark)}
            <span
              class="sync-mark"
              aria-hidden="true"
              style:left="{mark.left}px"
              style:top="{mark.top}px"
              style:width="{mark.width}px"
              style:height="{mark.height}px"
            ></span>
          {/each}
        </div>
      {/each}
    </div>
  </div>
</div>

<style>
  .viewer {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 0;
  }

  .toolbar {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 4px;
    min-height: 36px;
    flex-shrink: 0;
    padding: 3px 8px;
    background: var(--bg);
    border-bottom: 1px solid var(--border);
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }

  .pdf-search {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 8px;
    background: var(--bg-subtle);
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
  }

  .pdf-search-input {
    flex: 1;
    width: auto;
    min-width: 0;
    text-align: left;
    padding: 0 8px;
  }

  .pdf-search-count {
    font-size: 11px;
    color: var(--text-muted);
    white-space: nowrap;
  }

  .pdf-search-btn {
    width: 24px;
    height: 24px;
    border: 1px solid var(--border);
    border-radius: 4px;
    background: var(--editor);
    color: var(--text);
    cursor: pointer;
    font: inherit;
  }

  .pdf-search-btn:disabled {
    opacity: 0.45;
    cursor: default;
  }

  .grow {
    flex: 1;
  }

  input,
  select {
    height: 24px;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-sm);
    background: var(--editor);
    color: var(--text);
    font: inherit;
    font-variant-numeric: tabular-nums;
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
    position: relative;
    flex: none;
    background: #fff;
    border-radius: 2px;
    box-shadow:
      0 1px 2px rgb(0 0 0 / 0.14),
      0 6px 20px rgb(0 0 0 / 0.16);
  }

  .canvas {
    position: absolute;
    inset: 0;
  }

  .sync-mark {
    position: absolute;
    box-sizing: border-box;
    border: 1px solid #2966c1;
    outline: 1px solid rgb(255 255 255 / 0.6);
    background: rgb(83 154 255 / 0.22);
    pointer-events: none;
  }

  .page :global(canvas) {
    display: block;
    width: 100%;
    height: 100%;
  }

  .dim .page {
    filter: brightness(0.8);
  }
  .pages.spread {
    display: grid;
    grid-template-columns: repeat(2, max-content);
    justify-content: center;
    gap: 16px;
  }
</style>
