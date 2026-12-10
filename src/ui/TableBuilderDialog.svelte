<script lang="ts">
  import { t } from "../i18n/index.svelte";
  import { buildLatexTable, type TableAlign } from "../editor/insert";
  import Button from "./Button.svelte";
  import Dialog from "./Dialog.svelte";

  let {
    onclose,
    oninsert,
  }: {
    onclose: () => void;
    oninsert: (latex: string, booktabs: boolean) => void;
  } = $props();

  let rowCount = $state(3);
  let colCount = $state(3);
  let alignments = $state<TableAlign[]>(["l", "c", "r"]);
  let cells = $state<string[][]>([
    ["Column 1", "Column 2", "Column 3"],
    ["", "", ""],
    ["", "", ""],
  ]);
  let booktabs = $state(true);
  let headerRow = $state(true);
  let caption = $state("");
  let label = $state("tab:example");

  function resize(nextRows: number, nextCols: number) {
    const r = Math.min(12, Math.max(1, nextRows));
    const c = Math.min(8, Math.max(1, nextCols));
    rowCount = r;
    colCount = c;
    alignments = Array.from({ length: c }, (_, i) => alignments[i] ?? "l");
    cells = Array.from({ length: r }, (_, ri) =>
      Array.from({ length: c }, (_, ci) => cells[ri]?.[ci] ?? ""),
    );
  }

  function cycleAlign(colIdx: number) {
    const order: TableAlign[] = ["l", "c", "r"];
    const next = order[(order.indexOf(alignments[colIdx] ?? "l") + 1) % order.length] ?? "l";
    alignments = alignments.map((a, i) => (i === colIdx ? next : a));
  }

  function updateCell(ri: number, ci: number, value: string) {
    cells = cells.map((row, r) => (r === ri ? row.map((v, c) => (c === ci ? value : v)) : row));
  }

  const preview = $derived(
    buildLatexTable({
      rows: cells,
      alignments,
      booktabs,
      headerRow,
      caption,
      label,
    }),
  );
</script>

<Dialog title={t("tableBuilder.title")} {onclose} wide>
  <div class="builder">
    <div class="controls">
      <div class="stepper">
        <span>{t("tableBuilder.rows")}: <strong>{rowCount}</strong></span>
        <Button onclick={() => resize(rowCount - 1, colCount)} disabled={rowCount <= 1}>−</Button>
        <Button onclick={() => resize(rowCount + 1, colCount)} disabled={rowCount >= 12}>+</Button>
      </div>
      <div class="stepper">
        <span>{t("tableBuilder.cols")}: <strong>{colCount}</strong></span>
        <Button onclick={() => resize(rowCount, colCount - 1)} disabled={colCount <= 1}>−</Button>
        <Button onclick={() => resize(rowCount, colCount + 1)} disabled={colCount >= 8}>+</Button>
      </div>
      <label class="check">
        <input type="checkbox" bind:checked={headerRow} />
        <span>{t("tableBuilder.headerRow")}</span>
      </label>
      <label class="check">
        <input type="checkbox" bind:checked={booktabs} />
        <span>booktabs</span>
      </label>
    </div>

    <div class="grid-wrap">
      <table>
        <thead>
          <tr>
            {#each alignments as align, ci (ci)}
              <th>
                <button
                  type="button"
                  class="align-btn"
                  title={t("tableBuilder.align")}
                  onclick={() => cycleAlign(ci)}
                >
                  {align === "l" ? "Left (l)" : align === "c" ? "Center (c)" : "Right (r)"}
                </button>
              </th>
            {/each}
          </tr>
        </thead>
        <tbody>
          {#each cells as row, ri (ri)}
            <tr class:is-header={headerRow && ri === 0}>
              {#each row as val, ci (ci)}
                <td>
                  <input
                    value={val}
                    placeholder={ri === 0 && headerRow ? `H${ci + 1}` : ""}
                    oninput={(e) => updateCell(ri, ci, (e.currentTarget as HTMLInputElement).value)}
                  />
                </td>
              {/each}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>

    <div class="meta">
      <label>
        {t("tableBuilder.caption")}
        <input bind:value={caption} placeholder={t("tableBuilder.captionHint")} />
      </label>
      <label>
        {t("tableBuilder.label")}
        <input bind:value={label} placeholder="tab:results" />
      </label>
    </div>

    <pre class="code-preview"><code>{preview}</code></pre>
  </div>

  {#snippet actions()}
    <Button onclick={onclose}>{t("dialog.cancel")}</Button>
    <Button variant="primary" onclick={() => oninsert(preview, booktabs)}>
      {t("tableBuilder.insert")}
    </Button>
  {/snippet}
</Dialog>

<style>
  .builder {
    display: grid;
    gap: 12px;
    min-width: min(560px, 84vw);
  }

  .controls {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 12px;
  }

  .stepper {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 13px;
  }

  .check {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 13px;
    cursor: pointer;
  }

  .grid-wrap {
    overflow: auto;
    max-height: 220px;
    border: 1px solid var(--border);
    border-radius: 6px;
  }

  table {
    width: 100%;
    border-collapse: collapse;
  }

  th,
  td {
    border: 1px solid var(--border);
    padding: 0;
  }

  .align-btn {
    width: 100%;
    padding: 4px 6px;
    border: 0;
    background: var(--bg-subtle);
    color: var(--text-muted);
    font: inherit;
    font-size: 11px;
    cursor: pointer;
  }

  .align-btn:hover {
    color: var(--text);
  }

  td input {
    width: 100%;
    min-width: 72px;
    padding: 5px 7px;
    border: 0;
    background: var(--editor);
    color: var(--text);
    font: inherit;
    font-size: 12px;
  }

  tr.is-header td input {
    font-weight: 600;
    background: var(--bg-subtle);
  }

  .meta {
    display: grid;
    grid-template-columns: 1fr 180px;
    gap: 10px;
  }

  .meta label {
    display: grid;
    gap: 4px;
    font-size: 12px;
    color: var(--text-muted);
  }

  .meta input {
    padding: 6px 8px;
    border: 1px solid var(--border);
    border-radius: 5px;
    background: var(--editor);
    color: var(--text);
    font: inherit;
  }

  .code-preview {
    margin: 0;
    padding: 8px 10px;
    max-height: 120px;
    overflow: auto;
    border-radius: 6px;
    background: var(--bg-subtle);
    border: 1px solid var(--border);
    font-family: var(--mono);
    font-size: 11px;
    line-height: 1.4;
  }
</style>
