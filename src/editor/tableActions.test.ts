import { EditorState } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import {
  clearLatexTableCell,
  convertCsvToLatexTable,
  csvToLatexTableText,
  cycleTableColumnAlignment,
  deleteLatexTableColumn,
  deleteLatexTableRow,
  duplicateLatexTableRow,
  insertEmptyLatexTableRow,
  insertLatexTableColumn,
  insertTableRuleBelow,
  latexTableToCsv,
  latexTableToMarkdown,
  moveLatexTableColumn,
  moveLatexTableRow,
  sortLatexTableByColumn,
  toggleTableHeaderBold,
  toggleTableRowBreak,
  transposeLatexTable,
  upgradeTableToBooktabs,
} from "./tableActions";

describe("tableActions", () => {
  it("inserts a column after the cursor and updates the tabular column spec", () => {
    const doc = [
      "\\begin{tabular}{lcr}",
      "  \\toprule",
      "  Name & Score & Rank \\\\",
      "  \\midrule",
      "  Alice & 98 & 1 \\\\",
      "  Bob & 91 & 2 \\\\",
      "  \\bottomrule",
      "\\end{tabular}",
    ].join("\n");

    // Cursor inside "Alice" (column 0)
    const state = EditorState.create({
      doc,
      selection: { anchor: doc.indexOf("Alice") + 2 },
    });
    const next = state.update(insertLatexTableColumn(state)!).state;
    expect(next.doc.toString()).toBe(
      [
        "\\begin{tabular}{llcr}",
        "  \\toprule",
        "  Name &  & Score & Rank \\\\",
        "  \\midrule",
        "  Alice &  & 98 & 1 \\\\",
        "  Bob &  & 91 & 2 \\\\",
        "  \\bottomrule",
        "\\end{tabular}",
      ].join("\n"),
    );
  });

  it("deletes the column under the cursor and refuses to delete the last column", () => {
    const doc = [
      "\\begin{tabular}{lcr}",
      "  Name & Score & Rank \\\\",
      "  Alice & 98 & 1 \\\\",
      "\\end{tabular}",
    ].join("\n");

    // Cursor inside "98" (column 1)
    const state = EditorState.create({
      doc,
      selection: { anchor: doc.indexOf("98") },
    });
    const next = state.update(deleteLatexTableColumn(state)!).state;
    expect(next.doc.toString()).toBe(
      ["\\begin{tabular}{lr}", "  Name & Rank \\\\", "  Alice & 1 \\\\", "\\end{tabular}"].join(
        "\n",
      ),
    );

    const singleCol = ["\\begin{tabular}{l}", "  Only \\\\", "\\end{tabular}"].join("\n");
    const singleState = EditorState.create({
      doc: singleCol,
      selection: { anchor: singleCol.indexOf("Only") },
    });
    expect(deleteLatexTableColumn(singleState)).toBeNull();
  });

  it("converts CSV and TSV data into an aligned booktabs LaTeX table with inferred numeric alignment", () => {
    const csv = [
      'Model,"Accuracy, %",Latency',
      "Baseline_v1,91.2%,14.5",
      "Tinteiro_v2,96.8%,8.1",
    ].join("\n");

    expect(csvToLatexTableText(csv)).toBe(
      [
        "\\begin{tabular}{lrr}",
        "  \\toprule",
        "  Model        & Accuracy, \\% & Latency \\\\",
        "  \\midrule",
        "  Baseline\\_v1 & 91.2\\%       & 14.5 \\\\",
        "  Tinteiro\\_v2 & 96.8\\%       & 8.1 \\\\",
        "  \\bottomrule",
        "\\end{tabular}",
      ].join("\n"),
    );

    const tsv = "  Key\tValue\n  alpha\t10\n  beta\t20";
    const state = EditorState.create({ doc: tsv, selection: { anchor: 0, head: tsv.length } });
    const next = state.update(convertCsvToLatexTable(state)!).state;
    expect(next.doc.toString()).toContain("  \\begin{tabular}{lr}");
    expect(next.doc.toString()).toContain("    alpha & 10 \\\\");
  });

  it("duplicates the current table row and transposes a booktabs tabular", () => {
    const doc = [
      "\\begin{tabular}{lcr}",
      "  \\toprule",
      "  A & B & C \\\\",
      "  \\midrule",
      "  1 & 2 & 3 \\\\",
      "  \\bottomrule",
      "\\end{tabular}",
    ].join("\n");

    const dupState = EditorState.create({
      doc,
      selection: { anchor: doc.indexOf("1 & 2") },
    });
    const duplicated = dupState.update(duplicateLatexTableRow(dupState)!).state;
    expect(duplicated.doc.toString().match(/1 & 2 & 3 \\\\/g)?.length).toBe(2);

    const transState = EditorState.create({
      doc,
      selection: { anchor: doc.indexOf("A & B") },
    });
    const transposed = transState.update(transposeLatexTable(transState)!).state;
    expect(transposed.doc.toString()).toBe(
      [
        "\\begin{tabular}{ll}",
        "  \\toprule",
        "  A & 1 \\\\",
        "  \\midrule",
        "  B & 2 \\\\",
        "  C & 3 \\\\",
        "  \\bottomrule",
        "\\end{tabular}",
      ].join("\n"),
    );
  });

  it("sorts LaTeX table rows numerically by the active column and toggles asc/desc", () => {
    const doc = [
      "\\begin{tabular}{lr}",
      "  \\toprule",
      "  Model & Score \\\\",
      "  \\midrule",
      "  Gamma & 85.2 \\\\",
      "  Alpha & 94.1 \\\\",
      "  Beta  & 79.5 \\\\",
      "  \\bottomrule",
      "\\end{tabular}",
    ].join("\n");

    const s1 = EditorState.create({ doc, selection: { anchor: doc.indexOf("85.2") } });
    const asc = s1.update(sortLatexTableByColumn(s1)!).state;
    expect(asc.doc.toString()).toBe(
      [
        "\\begin{tabular}{lr}",
        "  \\toprule",
        "  Model & Score \\\\",
        "  \\midrule",
        "  Beta  & 79.5 \\\\",
        "  Gamma & 85.2 \\\\",
        "  Alpha & 94.1 \\\\",
        "  \\bottomrule",
        "\\end{tabular}",
      ].join("\n"),
    );

    const s2 = EditorState.create({
      doc: asc.doc.toString(),
      selection: { anchor: asc.doc.toString().indexOf("79.5") },
    });
    const desc = s2.update(sortLatexTableByColumn(s2)!).state;
    expect(desc.doc.toString()).toBe(
      [
        "\\begin{tabular}{lr}",
        "  \\toprule",
        "  Model & Score \\\\",
        "  \\midrule",
        "  Alpha & 94.1 \\\\",
        "  Gamma & 85.2 \\\\",
        "  Beta  & 79.5 \\\\",
        "  \\bottomrule",
        "\\end{tabular}",
      ].join("\n"),
    );
  });

  it("exports a LaTeX table to CSV and upgrades classic \\hline tables to booktabs", () => {
    const classic = [
      "\\begin{tabular}{|l|r|}",
      "  \\hline",
      "  Model & Accuracy, \\% \\\\",
      "  \\hline\\hline",
      "  Base\\_1 & 91.2\\% \\\\",
      "  \\hline",
      "\\end{tabular}",
    ].join("\n");

    const state = EditorState.create({
      doc: classic,
      selection: { anchor: classic.indexOf("Base") },
    });
    const exported = latexTableToCsv(state)!;
    expect(exported.rows).toBe(2);
    expect(exported.csv).toBe('Model,"Accuracy, %"\nBase_1,91.2%');

    const upgraded = state.update(upgradeTableToBooktabs(state)!).state;
    expect(upgraded.doc.toString()).toBe(
      [
        "\\begin{tabular}{lr}",
        "  \\toprule",
        "  Model & Accuracy, \\% \\\\",
        "  \\midrule",
        "  Base\\_1 & 91.2\\% \\\\",
        "  \\bottomrule",
        "\\end{tabular}",
      ].join("\n"),
    );
  });

  it("exports a LaTeX table to Markdown with column alignments and cycles column alignment", () => {
    const doc = [
      "\\begin{tabular}{lcr}",
      "  \\toprule",
      "  Model & Type & Score \\\\",
      "  \\midrule",
      "  Base\\_1 & Small & 91.2\\% \\\\",
      "  \\bottomrule",
      "\\end{tabular}",
    ].join("\n");

    const state = EditorState.create({ doc, selection: { anchor: doc.indexOf("Small") } });
    const exported = latexTableToMarkdown(state)!;
    expect(exported.rows).toBe(2);
    expect(exported.markdown).toBe(
      ["| Model | Type | Score |", "| --- | :---: | ---: |", "| Base_1 | Small | 91.2% |"].join(
        "\n",
      ),
    );

    const s2 = state.update(cycleTableColumnAlignment(state)!).state;
    expect(s2.doc.toString()).toContain("\\begin{tabular}{lrr}");
    const s3 = s2.update(cycleTableColumnAlignment(s2)!).state;
    expect(s3.doc.toString()).toContain("\\begin{tabular}{llr}");
  });

  it("moves the current table column left and right along with its column spec", () => {
    const doc = [
      "\\begin{tabular}{lcr}",
      "  A & B & C \\\\",
      "  1 & 2 & 3 \\\\",
      "\\end{tabular}",
    ].join("\n");

    const s1 = EditorState.create({ doc, selection: { anchor: doc.indexOf("B") } });
    const right = s1.update(moveLatexTableColumn(s1, 1)!).state;
    expect(right.doc.toString()).toBe(
      ["\\begin{tabular}{lrc}", "  A & C & B \\\\", "  1 & 3 & 2 \\\\", "\\end{tabular}"].join(
        "\n",
      ),
    );

    const s2 = EditorState.create({ doc, selection: { anchor: doc.indexOf("B") } });
    const left = s2.update(moveLatexTableColumn(s2, -1)!).state;
    expect(left.doc.toString()).toBe(
      ["\\begin{tabular}{clr}", "  B & A & C \\\\", "  2 & 1 & 3 \\\\", "\\end{tabular}"].join(
        "\n",
      ),
    );
  });

  it("moves table rows up and down while stopping at \\midrule boundaries", () => {
    const doc = [
      "\\begin{tabular}{lr}",
      "  \\toprule",
      "  Name & Score \\\\",
      "  \\midrule",
      "  Alice & 90 \\\\",
      "  Bob & 80 \\\\",
      "  \\bottomrule",
      "\\end{tabular}",
    ].join("\n");

    const sAlice = EditorState.create({ doc, selection: { anchor: doc.indexOf("Alice") } });
    // Cannot cross \midrule upward
    expect(moveLatexTableRow(sAlice, -1)).toBeNull();
    // Moves down below Bob
    const down = sAlice.update(moveLatexTableRow(sAlice, 1)!).state;
    expect(down.doc.toString()).toBe(
      [
        "\\begin{tabular}{lr}",
        "  \\toprule",
        "  Name & Score \\\\",
        "  \\midrule",
        "  Bob & 80 \\\\",
        "  Alice & 90 \\\\",
        "  \\bottomrule",
        "\\end{tabular}",
      ].join("\n"),
    );
    // Moves back up above Bob
    const backUp = down.update(moveLatexTableRow(down, -1)!).state;
    expect(backUp.doc.toString()).toBe(doc);
  });

  it("toggles \\textbf on table header cells and inserts \\midrule/\\hline below row", () => {
    const doc = [
      "\\begin{tabular}{lr}",
      "  \\toprule",
      "  Model & Score \\\\",
      "  \\midrule",
      "  Alpha & 95 \\\\",
      "  \\bottomrule",
      "\\end{tabular}",
    ].join("\n");

    const s1 = EditorState.create({ doc, selection: { anchor: doc.indexOf("Alpha") } });
    const bolded = s1.update(toggleTableHeaderBold(s1)!).state;
    expect(bolded.doc.toString()).toContain("  \\textbf{Model} & \\textbf{Score} \\\\");
    const unbolded = bolded.update(toggleTableHeaderBold(bolded)!).state;
    expect(unbolded.doc.toString()).toBe(doc);

    const withRule = s1.update(insertTableRuleBelow(s1)!).state;
    expect(withRule.doc.toString()).toContain("  Alpha & 95 \\\\\n  \\midrule\n  \\bottomrule");
  });

  it("clears the current table cell and inserts an empty table row below", () => {
    const doc = [
      "\\begin{tabular}{lcr}",
      "  \\toprule",
      "  Model & Type & Score \\\\",
      "  \\midrule",
      "  Alpha & Base & 95 \\\\",
      "  \\bottomrule",
      "\\end{tabular}",
    ].join("\n");

    const s1 = EditorState.create({ doc, selection: { anchor: doc.indexOf("Base") + 2 } });
    const cleared = s1.update(clearLatexTableCell(s1)!).state;
    expect(cleared.doc.toString()).toContain("  Alpha &  & 95 \\\\");
    expect(clearLatexTableCell(cleared)).toBeNull();

    const withRow = s1.update(insertEmptyLatexTableRow(s1)!).state;
    expect(withRow.doc.toString()).toContain(
      "  Alpha & Base & 95 \\\\\n   &  &  \\\\\n  \\bottomrule",
    );
  });

  it("deletes the current table row and toggles trailing \\\\ row breaks", () => {
    const doc = [
      "\\begin{tabular}{lr}",
      "  \\toprule",
      "  Alice & 90 \\\\ % best",
      "  Bob & 80 \\\\",
      "  \\bottomrule",
      "\\end{tabular}",
    ].join("\n");

    const sAlice = EditorState.create({ doc, selection: { anchor: doc.indexOf("Alice") } });
    const noBreak = sAlice.update(toggleTableRowBreak(sAlice)!).state;
    expect(noBreak.doc.toString()).toContain("  Alice & 90 % best");
    const restored = noBreak.update(toggleTableRowBreak(noBreak)!).state;
    expect(restored.doc.toString()).toContain("  Alice & 90 \\\\ % best");

    const sBob = EditorState.create({ doc, selection: { anchor: doc.indexOf("Bob") } });
    const deleted = sBob.update(deleteLatexTableRow(sBob)!).state;
    expect(deleted.doc.toString()).not.toContain("Bob & 80");
    expect(deleted.doc.toString()).toContain("  Alice & 90 \\\\ % best\n  \\bottomrule");
  });
});
