import { EditorState } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import { deleteLatexTableColumn, insertLatexTableColumn } from "./tableActions";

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
});
