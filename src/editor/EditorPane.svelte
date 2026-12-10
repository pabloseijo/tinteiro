<script lang="ts">
  import { t } from "../i18n/index.svelte";
  import {
    buffers,
    closeBuffer,
    editor,
    recoverBuffer,
    selectBuffer,
    type Buffer,
  } from "../state/editor.svelte";
  import { projectIndex } from "../state/index.svelte";
  import { layout, setFontSize } from "../state/layout.svelte";
  import Button from "../ui/Button.svelte";
  import IconButton from "../ui/IconButton.svelte";
  import Menu, { below, type MenuItem } from "../ui/Menu.svelte";
  import SymbolPickerDialog from "../ui/SymbolPickerDialog.svelte";
  import TableBuilderDialog from "../ui/TableBuilderDialog.svelte";
  import EditorSurface, { type EditorStatus } from "./EditorSurface.svelte";
  import type { FormatAction } from "./format";
  import { figureTemplate, symbolText } from "./insert";
  import SpellSettings from "./SpellSettings.svelte";

  let { ongotoline }: { ongotoline?: () => void } = $props();

  const active = $derived(editor.active === null ? undefined : buffers.get(editor.active));
  let surface = $state<EditorSurface>();
  let visualMode = $state(false);
  let tableBuilderOpen = $state(false);
  let symbolPickerOpen = $state(false);
  let menu = $state<{ items: MenuItem[]; x: number; y: number } | null>(null);
  let status = $state<EditorStatus | null>(null);

  export function insertText(text: string): void {
    surface?.insert(() => text);
  }

  export function foldAll(): void {
    surface?.foldAllSections();
  }

  export function unfoldAll(): void {
    surface?.unfoldAllSections();
  }

  export function sortLines(): void {
    surface?.sortLines();
  }

  export function trimWhitespace(): void {
    surface?.trimWhitespace();
  }

  export function insertDate(): void {
    surface?.insertDate();
  }

  export function wrapEnvironment(env: string): void {
    surface?.wrapEnvironment(env);
  }

  export function toggleStar(): void {
    surface?.toggleStar();
  }

  export function toggleMath(): void {
    surface?.toggleMath();
  }

  export function jumpMatchingEnv(): void {
    surface?.jumpMatchingEnv();
  }

  export function selectEnvironment(): void {
    surface?.selectEnvironment();
  }

  export function convertQuotes(): void {
    surface?.convertQuotes();
  }

  export function titleCase(): void {
    surface?.titleCase();
  }

  export function alignTable(): void {
    surface?.alignTable();
  }

  export function formatBibtex(): void {
    surface?.formatBibtex();
  }

  export function insertLabel(): void {
    surface?.insertLabel();
  }

  export function unwrapEnvironment(): void {
    surface?.unwrapEnvironment();
  }

  export function promoteSection(): void {
    surface?.promoteSection();
  }

  export function demoteSection(): void {
    surface?.demoteSection();
  }

  export function toggleLatexList(): void {
    surface?.toggleLatexList();
  }

  export function convertMarkdown(): void {
    surface?.convertMarkdown();
  }

  export function copyPlainText(): void {
    surface?.copyPlainText();
  }

  export function reflowParagraph(): void {
    surface?.reflowParagraph();
  }

  export function stripComments(): void {
    surface?.stripComments();
  }

  export function insertTableColumn(): void {
    surface?.insertTableColumn();
  }

  export function deleteTableColumn(): void {
    surface?.deleteTableColumn();
  }

  export function cycleDelimiters(): void {
    surface?.cycleDelimiters();
  }

  export function convertCsvToTable(): void {
    surface?.convertCsvToTable();
  }

  export function extractToInput(): void {
    void surface?.extractToInput();
  }

  export function renameLabel(): void {
    void surface?.renameLabel();
  }

  export function duplicateTableRow(): void {
    surface?.duplicateTableRow();
  }

  export function transposeTable(): void {
    surface?.transposeTable();
  }

  export function cycleMathEnv(): void {
    surface?.cycleMathEnv();
  }

  export function escapeLatex(): void {
    surface?.escapeLatex();
  }

  export function sortPackages(): void {
    surface?.sortPackages();
  }

  export function sortCiteKeys(): void {
    surface?.sortCiteKeys();
  }

  export function deduplicateBibtex(): void {
    surface?.deduplicateBibtex();
  }

  export function joinLines(): void {
    surface?.joinLines();
  }

  export function duplicateLine(): void {
    surface?.duplicateLine();
  }

  export function insertTodo(): void {
    surface?.insertTodo();
  }

  export function nextTodo(): void {
    surface?.nextTodo();
  }

  export function slashToFrac(): void {
    surface?.slashToFrac();
  }

  export function toUppercase(): void {
    surface?.toUppercase();
  }

  export function toLowercase(): void {
    surface?.toLowercase();
  }

  export function deduplicateLines(): void {
    surface?.deduplicateLines();
  }

  export function collapseBlanks(): void {
    surface?.collapseBlanks();
  }

  export function unwrapCommand(): void {
    surface?.unwrapCommand();
  }

  export function cycleMatrixEnv(): void {
    surface?.cycleMatrixEnv();
  }

  export function toggleInlineMath(): void {
    surface?.toggleInlineMath();
  }

  export function toLatexAccents(): void {
    surface?.toLatexAccents();
  }

  export function toUnicodeAccents(): void {
    surface?.toUnicodeAccents();
  }

  export function nextSection(): void {
    surface?.nextSection();
  }

  export function prevSection(): void {
    surface?.prevSection();
  }

  export function sentencePerLine(): void {
    surface?.sentencePerLine();
  }

  export function normalizeWhitespace(): void {
    surface?.normalizeWhitespace();
  }

  export function cycleCite(): void {
    surface?.cycleCite();
  }

  export function cycleRef(): void {
    surface?.cycleRef();
  }

  export function swapSubSuper(): void {
    surface?.swapSubSuper();
  }

  export function insertFootnote(): void {
    surface?.insertFootnote();
  }

  export function wrapMathText(): void {
    surface?.wrapMathText();
  }

  export function fixMathFunctions(): void {
    surface?.fixMathFunctions();
  }

  export function sortTableByColumn(): void {
    surface?.sortTableByColumn();
  }

  export function reverseLines(): void {
    surface?.reverseLines();
  }

  export function insertNbsp(): void {
    surface?.insertNbsp();
  }

  export function smartDashes(): void {
    surface?.smartDashes();
  }

  export function cycleFontMath(): void {
    surface?.cycleFontMath();
  }

  export function cycleMultiply(): void {
    surface?.cycleMultiply();
  }

  export function copyTableCsv(): void {
    surface?.copyTableCsv();
  }

  export function upgradeBooktabs(): void {
    surface?.upgradeBooktabs();
  }

  export function linkifyUrl(): void {
    surface?.linkifyUrl();
  }

  export function cycleStyleText(): void {
    surface?.cycleStyleText();
  }

  export function cycleRelation(): void {
    surface?.cycleRelation();
  }

  export function toggleMathDisplayStyle(): void {
    surface?.toggleMathDisplayStyle();
  }

  export function cleanBibtexFields(): void {
    surface?.cleanBibtexFields();
  }

  export function normalizeDois(): void {
    surface?.normalizeDois();
  }

  export function toggleItem(): void {
    surface?.toggleItem();
  }

  export function copyOutline(): void {
    surface?.copyOutline();
  }

  export function cycleAccentMath(): void {
    surface?.cycleAccentMath();
  }

  export function cycleBigOp(): void {
    surface?.cycleBigOp();
  }

  export function protectAcronyms(): void {
    surface?.protectAcronyms();
  }

  export function normalizePages(): void {
    surface?.normalizePages();
  }

  export function copyTableMarkdown(): void {
    surface?.copyTableMarkdown();
  }

  export function cycleColumnAlign(): void {
    surface?.cycleColumnAlign();
  }

  export function cycleFloat(): void {
    surface?.cycleFloat();
  }

  export function deduplicatePackages(): void {
    surface?.deduplicatePackages();
  }

  export function cycleDots(): void {
    surface?.cycleDots();
  }

  export function toggleDisplayMath(): void {
    surface?.toggleDisplayMath();
  }

  export function moveTableColLeft(): void {
    surface?.moveTableColLeft();
  }

  export function moveTableColRight(): void {
    surface?.moveTableColRight();
  }

  export function insertCases(): void {
    surface?.insertCases();
  }

  export function sortListItems(): void {
    surface?.sortListItems();
  }

  export function cycleSetOp(): void {
    surface?.cycleSetOp();
  }

  export function toggleMathSqrt(): void {
    surface?.toggleMathSqrt();
  }

  export function moveTableRowUp(): void {
    surface?.moveTableRowUp();
  }

  export function moveTableRowDown(): void {
    surface?.moveTableRowDown();
  }

  export function cycleTheoremEnv(): void {
    surface?.cycleTheoremEnv();
  }

  export function copyCiteKeys(): void {
    surface?.copyCiteKeys();
  }

  export function cycleSpaceMath(): void {
    surface?.cycleSpaceMath();
  }

  export function toggleGreek(): void {
    surface?.toggleGreek();
  }

  export function boldTableHeader(): void {
    surface?.boldTableHeader();
  }

  export function insertTableMidrule(): void {
    surface?.insertTableMidrule();
  }

  export function copyAllLabels(): void {
    surface?.copyAllLabels();
  }

  export function toggleCentering(): void {
    surface?.toggleCentering();
  }

  export function toggleLimitsMath(): void {
    surface?.toggleLimitsMath();
  }

  export function cycleFrac(): void {
    surface?.cycleFrac();
  }

  export function clearTableCell(): void {
    surface?.clearTableCell();
  }

  export function insertEmptyTableRow(): void {
    surface?.insertEmptyTableRow();
  }

  export function normalizeMonths(): void {
    surface?.normalizeMonths();
  }

  export function cycleListEnv(): void {
    surface?.cycleListEnv();
  }

  export function cycleBinom(): void {
    surface?.cycleBinom();
  }

  export function cycleBraceAnnot(): void {
    surface?.cycleBraceAnnot();
  }

  export function deleteTableRow(): void {
    surface?.deleteTableRow();
  }

  export function toggleRowBreak(): void {
    surface?.toggleRowBreak();
  }

  export function stripBibUrlsWithDoi(): void {
    surface?.stripBibUrlsWithDoi();
  }

  export function toggleCommentEnv(): void {
    surface?.toggleCommentEnv();
  }

  function runFormat(action: FormatAction): void {
    surface?.format(action);
  }

  function openInsert(element: Element) {
    const at = below(element);
    const graphics = active ? (projectIndex(active.project)?.files.graphics ?? []) : [];
    const show = (items: MenuItem[]) => (menu = { items, ...at });
    menu = {
      ...at,
      items: [
        {
          label: t("insert.table"),
          onclick: () => (tableBuilderOpen = true),
        },
        {
          label: t("insert.figure"),
          icon: "image",
          onclick: () =>
            show(
              graphics.length
                ? graphics.map((path) => ({
                    label: path,
                    onclick: () =>
                      surface?.insert((selected) => figureTemplate(path, selected), "graphicx"),
                  }))
                : [{ label: t("insert.noFigures"), onclick: () => {} }],
            ),
        },
        {
          label: t("insert.symbol"),
          onclick: () => (symbolPickerOpen = true),
        },
      ],
    };
  }
  let recovering = $state(false);

  async function recover(entry: (typeof editor.recovery)[number], restore: boolean) {
    recovering = true;
    try {
      await recoverBuffer(entry, restore);
    } finally {
      recovering = false;
    }
  }

  function onZoomKey(event: KeyboardEvent): void {
    if (!(event.ctrlKey || event.metaKey) || event.altKey) return;
    if (event.key === "=" || event.key === "+") {
      event.preventDefault();
      setFontSize(layout.fontSize + 1);
    } else if (event.key === "-") {
      event.preventDefault();
      setFontSize(layout.fontSize - 1);
    } else if (event.key === "0") {
      event.preventDefault();
      setFontSize(14);
    }
  }

  async function closeBuffers(targets: Buffer[]): Promise<void> {
    for (const target of targets) {
      await closeBuffer(target);
    }
  }

  function openTabMenu(event: MouseEvent, target: Buffer): void {
    event.preventDefault();
    const others = [...buffers.values()].filter((item) => item !== target);
    const all = [...buffers.values()];
    const items: MenuItem[] = [
      {
        label: t("editor.tabClose"),
        onclick: () => void closeBuffer(target),
      },
      ...(others.length
        ? [
            {
              label: t("editor.tabCloseOthers"),
              onclick: () => void closeBuffers(others),
            },
          ]
        : []),
      {
        label: t("editor.tabCloseAll"),
        onclick: () => void closeBuffers(all),
      },
      {
        label: t("editor.tabCopyPath"),
        onclick: () => void navigator.clipboard?.writeText(target.path),
      },
    ];
    menu = {
      x: event.clientX,
      y: event.clientY,
      items,
    };
  }
</script>

<svelte:window onkeydown={onZoomKey} />

<section class="pane" aria-label={t("editor.title")} style:--editor-font-size="{layout.fontSize}px">
  {#each editor.recovery as entry (entry.rel)}
    <div class="banner">
      <span>{t("editor.recovery", { path: entry.rel })}</span>
      <Button disabled={recovering} variant="primary" onclick={() => recover(entry, true)}>
        {t("editor.recover")}
      </Button>
      <Button disabled={recovering} onclick={() => recover(entry, false)}>
        {t("editor.discard")}
      </Button>
    </div>
  {/each}
  {#if buffers.size}
    <div class="bar">
      <div class="tabs" role="group" aria-label={t("editor.openFiles")}>
        {#each buffers.values() as buffer (buffer.path)}
          <div
            class="tab"
            class:current={buffer === active}
            role="presentation"
            oncontextmenu={(event) => openTabMenu(event, buffer)}
            onauxclick={(event) => {
              if (event.button === 1) {
                event.preventDefault();
                void closeBuffer(buffer);
              }
            }}
          >
            <button
              type="button"
              class="file"
              aria-pressed={buffer === active}
              title={buffer.path}
              onclick={() => selectBuffer(buffer)}
            >
              <span>{buffer.name}</span>
              {#if buffer.dirty}
                <span class="dot" role="img" aria-label={t("editor.unsaved")}></span>
              {/if}
            </button>
            <IconButton
              icon="x"
              label={t("editor.closeFile", { name: buffer.name })}
              onclick={() => closeBuffer(buffer)}
            />
          </div>
        {/each}
      </div>
      {#if active}
        <div class="actions">
          {#if /\.(tex|ltx)$/i.test(active.path)}
            <div class="mode-toggle" role="group" aria-label={t("editor.mode")}>
              <button
                type="button"
                class:selected={!visualMode}
                aria-pressed={!visualMode}
                onclick={() => (visualMode = false)}
              >
                {t("editor.source")}
              </button>
              <button
                type="button"
                class:selected={visualMode}
                aria-pressed={visualMode}
                onclick={() => (visualMode = true)}
              >
                {t("editor.visual")}
              </button>
            </div>
          {/if}
          <SpellSettings />
          {#if /\.(tex|ltx)$/i.test(active.path) && !active.readOnly}
            <IconButton
              icon="plus"
              label={t("insert.title")}
              onclick={(event) => openInsert(event.currentTarget as Element)}
            />
          {/if}
          <IconButton icon="search" label={t("editor.search")} onclick={() => surface?.search()} />
          <IconButton icon="save" label={t("editor.save")} onclick={() => active?.save()} />
        </div>
      {/if}
    </div>
  {/if}
  {#if active && /\.(tex|ltx)$/i.test(active.path) && !active.readOnly}
    <div class="fmt-bar" role="toolbar" aria-label={t("format.toolbar")}>
      <button
        type="button"
        class="fmt-btn bold"
        title={`${t("format.bold")} (Ctrl+B)`}
        onclick={() => runFormat("bold")}
      >
        B
      </button>
      <button
        type="button"
        class="fmt-btn italic"
        title={`${t("format.italic")} (Ctrl+I)`}
        onclick={() => runFormat("italic")}
      >
        I
      </button>
      <button
        type="button"
        class="fmt-btn mono"
        title={`${t("format.code")} (Ctrl+E)`}
        onclick={() => runFormat("code")}
      >
        &lt;/&gt;
      </button>
      <span class="fmt-sep" aria-hidden="true"></span>
      <button
        type="button"
        class="fmt-btn"
        title={t("format.section")}
        onclick={() => runFormat("section")}
      >
        H1
      </button>
      <button
        type="button"
        class="fmt-btn"
        title={t("format.subsection")}
        onclick={() => runFormat("subsection")}
      >
        H2
      </button>
      <span class="fmt-sep" aria-hidden="true"></span>
      <button
        type="button"
        class="fmt-btn mono"
        title={t("format.inlineMath")}
        onclick={() => runFormat("inlineMath")}
      >
        $x$
      </button>
      <button
        type="button"
        class="fmt-btn"
        title={t("format.displayMath")}
        onclick={() => runFormat("displayMath")}
      >
        ∑
      </button>
      <span class="fmt-sep" aria-hidden="true"></span>
      <button
        type="button"
        class="fmt-btn"
        title={t("format.itemize")}
        onclick={() => runFormat("itemize")}
      >
        •
      </button>
      <button
        type="button"
        class="fmt-btn"
        title={t("format.enumerate")}
        onclick={() => runFormat("enumerate")}
      >
        1.
      </button>
      <span class="fmt-sep" aria-hidden="true"></span>
      <button
        type="button"
        class="fmt-btn mono"
        title={t("format.cite")}
        onclick={() => runFormat("cite")}
      >
        [1]
      </button>
      <button
        type="button"
        class="fmt-btn"
        title={t("format.ref")}
        onclick={() => runFormat("ref")}
      >
        §
      </button>
      <button
        type="button"
        class="fmt-btn mono"
        title={`${t("format.comment")} (Ctrl+/)`}
        onclick={() => runFormat("comment")}
      >
        %
      </button>
      <span class="fmt-sep" aria-hidden="true"></span>
      <button
        type="button"
        class="fmt-btn"
        title={t("insert.table")}
        onclick={() => (tableBuilderOpen = true)}
      >
        ⊞
      </button>
      <button
        type="button"
        class="fmt-btn"
        title={t("insert.symbol")}
        onclick={() => (symbolPickerOpen = true)}
      >
        Ω
      </button>
    </div>
  {/if}
  {#if active}
    {#if active.conflict !== undefined}
      <div class="banner" role="status">
        <span>{t(active.conflict ? "editor.changed" : "editor.removed")}</span>
        <Button disabled={active.locked} onclick={() => active?.reload()}>
          {t("editor.reload")}
        </Button>
        <Button
          disabled={active.locked || active.readOnly || !!active.conflict?.read_only}
          onclick={() => active?.keepMine()}
        >
          {t("editor.keep")}
        </Button>
      </div>
    {:else if active.readOnly}
      <div class="banner" role="status">{t("error.read_only")}</div>
    {/if}
    <div class="document">
      {#key active}
        <EditorSurface
          buffer={active}
          {visualMode}
          onstatus={(next) => (status = next)}
          bind:this={surface}
        />
      {/key}
    </div>
    {#if status}
      <div class="status-bar" aria-live="off">
        <span class="status-group">
          <button
            type="button"
            class="status-toggle"
            title={t("goToLine.title")}
            onclick={() => ongotoline?.()}
          >
            {t("status.position", { line: status.line, col: status.col })}
          </button>
          {#if status.selected > 0}
            <span class="status-sep" aria-hidden="true">·</span>
            <span>{t("status.selected", { count: status.selected })}</span>
          {/if}
        </span>
        <span
          class="status-group"
          title={t("status.statsTitle", {
            words: status.stats.words,
            chars: status.stats.chars,
            math: status.stats.mathBlocks,
            lines: status.stats.lines,
          })}
        >
          <span>{t("status.words", { count: status.stats.words })}</span>
          <span class="status-sep" aria-hidden="true">·</span>
          <span>{t("status.chars", { count: status.stats.chars })}</span>
          <span class="status-sep" aria-hidden="true">·</span>
          <button
            type="button"
            class="status-toggle"
            aria-pressed={layout.wrap}
            onclick={() => (layout.wrap = !layout.wrap)}
          >
            {layout.wrap ? t("status.wrapOn") : t("status.wrapOff")}
          </button>
          <span class="status-sep" aria-hidden="true">·</span>
          <span class="font-zoom">
            <button
              type="button"
              class="status-toggle"
              title={t("status.fontSmaller")}
              onclick={() => setFontSize(layout.fontSize - 1)}
            >
              −
            </button>
            <button
              type="button"
              class="status-toggle"
              title={t("status.fontReset")}
              onclick={() => setFontSize(14)}
            >
              {layout.fontSize}px
            </button>
            <button
              type="button"
              class="status-toggle"
              title={t("status.fontLarger")}
              onclick={() => setFontSize(layout.fontSize + 1)}
            >
              +
            </button>
          </span>
        </span>
      </div>
    {/if}
  {:else}
    <p class="empty">{t("editor.empty")}</p>
  {/if}
</section>
{#if menu}
  <Menu {...menu} onclose={() => (menu = null)} />
{/if}
{#if tableBuilderOpen}
  <TableBuilderDialog
    onclose={() => (tableBuilderOpen = false)}
    oninsert={(latex, useBooktabs) => {
      tableBuilderOpen = false;
      surface?.insert(() => latex, useBooktabs ? "booktabs" : undefined);
    }}
  />
{/if}
{#if symbolPickerOpen}
  <SymbolPickerDialog
    onclose={() => (symbolPickerOpen = false)}
    onselect={(command) => {
      symbolPickerOpen = false;
      surface?.insert((_, before) => symbolText(command, before));
    }}
  />
{/if}

<style>
  .pane {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    background: var(--editor);
  }

  .bar,
  .tabs,
  .tab,
  .actions,
  .banner {
    display: flex;
    align-items: center;
  }

  .bar {
    flex-wrap: wrap;
    min-width: 0;
    background: var(--bg);
    border-bottom: 1px solid var(--border);
  }

  .fmt-bar {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 2px;
    padding: 4px 8px;
    background: var(--bg-subtle);
    border-bottom: 1px solid var(--border);
  }

  .fmt-btn {
    min-width: 26px;
    height: 24px;
    padding: 0 6px;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text);
    font: inherit;
    font-size: 12px;
    cursor: pointer;
    transition:
      background-color var(--ease),
      border-color var(--ease),
      transform var(--ease);
  }

  .fmt-btn:hover {
    background: var(--editor);
    border-color: var(--border);
    box-shadow: var(--shadow-xs);
  }

  .fmt-btn:active {
    transform: scale(0.95);
  }

  .fmt-btn.bold {
    font-weight: 700;
  }

  .fmt-btn.italic {
    font-style: italic;
    font-family: Georgia, serif;
  }

  .fmt-btn.mono {
    font-family: var(--mono);
    font-size: 11px;
  }

  .fmt-sep {
    width: 1px;
    height: 14px;
    background: var(--border);
    margin: 0 1px;
  }

  .tabs {
    flex: 1 1 160px;
    overflow-x: auto;
  }

  .tab {
    flex-shrink: 0;
    height: 34px;
    max-width: 210px;
    border-right: 1px solid var(--border);
    border-bottom: 2px solid transparent;
    padding-right: 3px;
    transition: background-color var(--ease);
  }

  .tab:hover:not(.current) {
    background: var(--hover);
  }

  .current {
    border-bottom-color: var(--accent);
    background: var(--editor);
  }

  .file {
    display: flex;
    align-items: center;
    gap: 7px;
    min-width: 0;
    border: 0;
    background: transparent;
    color: var(--text);
    font: inherit;
    height: 100%;
    padding: 0 8px 0 11px;
    cursor: pointer;
  }

  .file span:first-child {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .dot {
    flex: 0 0 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--accent);
  }

  .actions {
    gap: 4px;
    padding: 0 3px;
  }

  .mode-toggle {
    display: inline-flex;
    padding: 2px;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-sm);
    background: var(--panel);
    gap: 2px;
  }

  .mode-toggle button {
    height: 22px;
    padding: 0 8px;
    border: 0;
    border-radius: 3px;
    background: transparent;
    color: var(--text-muted);
    font: inherit;
    font-size: 11px;
    font-weight: 500;
    cursor: pointer;
    transition:
      background-color var(--ease),
      color var(--ease);
  }

  .mode-toggle button:hover:not(.selected) {
    color: var(--text);
  }

  .mode-toggle button.selected {
    background: var(--editor);
    color: var(--text);
    font-weight: 600;
    box-shadow: var(--shadow-xs);
  }

  .banner {
    flex-wrap: wrap;
    gap: 6px;
    padding: 6px 8px;
    background: var(--panel);
    border-bottom: 1px solid var(--border);
  }

  .banner span {
    flex: 1 1 11rem;
    overflow-wrap: anywhere;
  }

  .document {
    flex: 1;
    min-height: 0;
  }

  .status-bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0 12px;
    min-height: 24px;
    padding: 0 10px;
    flex-shrink: 0;
    background: var(--bg);
    border-top: 1px solid var(--border);
    color: var(--text-muted);
    font-size: 11px;
    font-variant-numeric: tabular-nums;
    user-select: none;
  }

  .status-group {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    white-space: nowrap;
  }

  .status-sep {
    opacity: 0.55;
  }

  .status-toggle {
    border: 0;
    border-radius: 3px;
    padding: 1px 5px;
    background: transparent;
    color: var(--text-muted);
    font: inherit;
    cursor: pointer;
    transition:
      background-color var(--ease),
      color var(--ease);
  }

  .status-toggle:hover {
    background: var(--hover);
    color: var(--text);
  }

  .font-zoom {
    display: inline-flex;
    align-items: center;
    gap: 1px;
  }

  .empty {
    margin: auto;
    color: var(--text-muted);
  }
</style>
