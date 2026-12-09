import { EditorState } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import {
  addNonBreakingSpaces,
  collapseBlankLines,
  convertTypographicDashes,
  cycleFloatPlacement,
  cycleListEnvironment,
  cycleTheoremEnvironment,
  deduplicateSelectedLines,
  deduplicateUsepackages,
  duplicateLineOrSelection,
  escapeLatexSelection,
  escapeLatexSpecialsText,
  extractDocumentOutlineMarkdown,
  extractUniqueLabels,
  insertCasesEnvironment,
  insertTodoComment,
  joinSelectedLines,
  jumpLatexSection,
  jumpNextTodo,
  normalizeLatexWhitespace,
  oneSentencePerLine,
  reflowLatexParagraph,
  reverseSelectedLines,
  sortLatexListItems,
  sortUsepackagePreamble,
  stripLatexComments,
  stripLatexCommentsText,
  toggleCommentEnvironment,
  toggleFloatCentering,
  toggleItemPrefix,
  wrapLatexProse,
} from "./paragraphActions";

describe("paragraphActions", () => {
  it("reflows a prose paragraph at 80 columns without breaking math or command arguments", () => {
    const input =
      "  We evaluate our approach on standard benchmarks with $a + b = c$ and \\cite{smith2024, jones2025} across multiple environments.";
    const wrapped = wrapLatexProse(input, 50, "  ");
    const lines = wrapped.split("\n");
    expect(lines.length).toBeGreaterThan(2);
    expect(lines.every((l) => l.startsWith("  "))).toBe(true);
    expect(wrapped).toContain("$a + b = c$");
    expect(wrapped).toContain("\\cite{smith2024, jones2025}");

    const doc = "\\section{Intro}\nShort line one\nand short line two.\n\nNext paragraph.";
    const state = EditorState.create({
      doc,
      selection: { anchor: doc.indexOf("Short") + 2 },
    });
    const next = state.update(reflowLatexParagraph(state, 80)!).state;
    expect(next.doc.toString()).toBe(
      "\\section{Intro}\nShort line one and short line two.\n\nNext paragraph.",
    );
  });

  it("strips LaTeX comments while preserving escaped percent signs and verbatim blocks", () => {
    const tex = [
      "% Full-line comment to remove",
      "We achieved 95\\% accuracy % inline note",
      "\\begin{verbatim}",
      "% keep this verbatim comment",
      "\\end{verbatim}",
      "Done.",
    ].join("\n");

    expect(stripLatexCommentsText(tex)).toBe(
      [
        "We achieved 95\\% accuracy",
        "\\begin{verbatim}",
        "% keep this verbatim comment",
        "\\end{verbatim}",
        "Done.",
      ].join("\n"),
    );

    const state = EditorState.create({ doc: tex });
    const next = state.update(stripLatexComments(state)!).state;
    expect(next.doc.toString()).not.toContain("inline note");
    expect(next.doc.toString()).toContain("95\\% accuracy");
  });

  it("escapes LaTeX special characters without double-escaping existing escapes", () => {
    expect(escapeLatexSpecialsText("100% & my_var #1 $5 ~a ^2 \\%already")).toBe(
      "100\\% \\& my\\_var \\#1 \\$5 \\textasciitilde{}a \\textasciicircum{}2 \\%already",
    );
    const state = EditorState.create({ doc: "foo_bar & 50%", selection: { anchor: 0, head: 13 } });
    const next = state.update(escapeLatexSelection(state)!).state;
    expect(next.doc.toString()).toBe("foo\\_bar \\& 50\\%");
  });

  it("sorts contiguous \\usepackage blocks in the preamble keeping hyperref and cleveref last", () => {
    const doc = [
      "\\documentclass{article}",
      "\\usepackage{cleveref}",
      "\\usepackage{tikz}",
      "\\usepackage{hyperref}",
      "\\usepackage[utf8]{inputenc}",
      "\\usepackage{amsmath}",
      "\\begin{document}",
      "Body",
      "\\end{document}",
    ].join("\n");

    const state = EditorState.create({ doc });
    const next = state.update(sortUsepackagePreamble(state)!).state;
    expect(next.doc.toString()).toBe(
      [
        "\\documentclass{article}",
        "\\usepackage{amsmath}",
        "\\usepackage[utf8]{inputenc}",
        "\\usepackage{tikz}",
        "\\usepackage{hyperref}",
        "\\usepackage{cleveref}",
        "\\begin{document}",
        "Body",
        "\\end{document}",
      ].join("\n"),
    );
  });

  it("joins lines cleanly (including comment lines) and duplicates lines or selections", () => {
    const doc = "  % First part\n  % second part\nNext";
    const joinState = EditorState.create({ doc, selection: { anchor: 4 } });
    const joined = joinState.update(joinSelectedLines(joinState)!).state;
    expect(joined.doc.toString()).toBe("  % First part second part\nNext");

    const dupLineState = EditorState.create({ doc: "Hello\nWorld", selection: { anchor: 2 } });
    const dupLine = dupLineState.update(duplicateLineOrSelection(dupLineState)!).state;
    expect(dupLine.doc.toString()).toBe("Hello\nHello\nWorld");
    expect(dupLine.selection.main.head).toBe(8);

    const dupSelState = EditorState.create({
      doc: "alpha beta",
      selection: { anchor: 0, head: 5 },
    });
    const dupSel = dupSelState.update(duplicateLineOrSelection(dupSelState)!).state;
    expect(dupSel.doc.toString()).toBe("alphaalpha beta");
  });

  it("inserts a dated TODO comment and cycles through TODO/FIXME markers with wrap-around", () => {
    const fixedDate = new Date(2026, 11, 7);
    const state = EditorState.create({
      doc: "Check citation",
      selection: { anchor: 0, head: 14 },
    });
    const inserted = state.update(insertTodoComment(state, fixedDate)!).state;
    expect(inserted.doc.toString()).toBe("% TODO(2026-12-07): Check citation");

    const doc = "Intro\n% TODO: add figure\nBody\n\\todo{verify proof}\n% FIXME: typo";
    const s1 = EditorState.create({ doc, selection: { anchor: 0 } });
    const h1 = jumpNextTodo(s1)!;
    expect(h1.index).toBe(1);
    expect(h1.total).toBe(3);

    const s2 = s1.update(h1.spec).state;
    const h2 = jumpNextTodo(s2)!;
    expect(h2.index).toBe(2);

    const s3 = s2.update(h2.spec).state;
    const h3 = jumpNextTodo(s3)!;
    expect(h3.index).toBe(3);

    const s4 = s3.update(h3.spec).state;
    const h4 = jumpNextTodo(s4)!;
    expect(h4.index).toBe(1);
  });

  it("deduplicates selected lines preserving order and collapses consecutive blank lines", () => {
    const dupDoc = "alpha\nbeta\nalpha\ngamma\nbeta";
    const dupState = EditorState.create({
      doc: dupDoc,
      selection: { anchor: 0, head: dupDoc.length },
    });
    const deduped = dupState.update(deduplicateSelectedLines(dupState)!).state;
    expect(deduped.doc.toString()).toBe("alpha\nbeta\ngamma");

    const blankDoc = "Para 1\n\n   \n\nPara 2\n\n\nPara 3";
    const blankState = EditorState.create({ doc: blankDoc });
    const collapsed = blankState.update(collapseBlankLines(blankState)!).state;
    expect(collapsed.doc.toString()).toBe("Para 1\n\nPara 2\n\nPara 3");
    expect(collapseBlankLines(collapsed)).toBeNull();
  });

  it("jumps forward and backward across LaTeX section headings with wrap-around", () => {
    const doc = [
      "\\section{Introduction}",
      "Text.",
      "% \\section{Commented out}",
      "\\subsection*{Methods}",
      "Details.",
      "\\section[Short]{Conclusion}",
    ].join("\n");

    const s0 = EditorState.create({ doc, selection: { anchor: 0 } });
    const h1 = jumpLatexSection(s0, 1)!;
    expect(h1.index).toBe(2);
    expect(h1.total).toBe(3);
    expect(h1.title).toBe("Methods");

    const s1 = s0.update(h1.spec).state;
    const h2 = jumpLatexSection(s1, 1)!;
    expect(h2.index).toBe(3);
    expect(h2.title).toBe("Conclusion");

    const s2 = s1.update(h2.spec).state;
    const h3 = jumpLatexSection(s2, 1)!;
    expect(h3.index).toBe(1);
    expect(h3.title).toBe("Introduction");

    const s3 = s2.update(h3.spec).state;
    const prev = jumpLatexSection(s3, -1)!;
    expect(prev.index).toBe(3);
    expect(prev.title).toBe("Conclusion");
  });

  it("splits paragraphs into one sentence per line respecting abbreviations and normalizes whitespace", () => {
    const doc =
      "  See Fig. 1 for details (e.g. $x = 1$). We verify this result! Does it hold? Yes.";
    const s1 = EditorState.create({ doc, selection: { anchor: 5 } });
    const split = s1.update(oneSentencePerLine(s1)!).state;
    expect(split.doc.toString()).toBe(
      [
        "  See Fig. 1 for details (e.g. $x = 1$).",
        "  We verify this result!",
        "  Does it hold?",
        "  Yes.",
      ].join("\n"),
    );

    const messy = "\tHello   world  \n  a  &  b  \nPlain   text.\t";
    const s2 = EditorState.create({ doc: messy });
    const norm = s2.update(normalizeLatexWhitespace(s2)!).state;
    expect(norm.doc.toString()).toBe("  Hello world\n  a  &  b\nPlain text.");

    const revDoc = "one\ntwo\nthree";
    const s3 = EditorState.create({ doc: revDoc, selection: { anchor: 0, head: revDoc.length } });
    const rev = s3.update(reverseSelectedLines(s3)!).state;
    expect(rev.doc.toString()).toBe("three\ntwo\none");
  });

  it("inserts non-breaking spaces before \\ref/\\cite and converts typographic dashes safely", () => {
    const doc = [
      "See Fig. \\ref{fig:1} and \\cite{smith2024} in pp. 10-20 - a key result.",
      "Math $a - b = 1-2$ and \\label{fig:1-2} % comment 1-2 \\ref{x}",
    ].join("\n");

    const s1 = EditorState.create({ doc });
    const nbsp = s1.update(addNonBreakingSpaces(s1)!).state;
    expect(nbsp.doc.toString()).toBe(
      [
        "See Fig.~\\ref{fig:1} and~\\cite{smith2024} in pp. 10-20 - a key result.",
        "Math $a - b = 1-2$ and \\label{fig:1-2} % comment 1-2 \\ref{x}",
      ].join("\n"),
    );

    const dashed = nbsp.update(convertTypographicDashes(nbsp)!).state;
    expect(dashed.doc.toString()).toBe(
      [
        "See Fig.~\\ref{fig:1} and~\\cite{smith2024} in pp. 10--20 --- a key result.",
        "Math $a - b = 1-2$ and \\label{fig:1-2} % comment 1-2 \\ref{x}",
      ].join("\n"),
    );
  });

  it("toggles \\item prefix on selected lines while preserving indentation and blank lines", () => {
    const doc = "  Alpha\n\n  Beta";
    const s1 = EditorState.create({ doc, selection: { anchor: 0, head: doc.length } });
    const spec1 = toggleItemPrefix(s1);
    expect(spec1).not.toBeNull();
    const s2 = s1.update(spec1!).state;
    expect(s2.doc.toString()).toBe("  \\item Alpha\n\n  \\item Beta");

    const spec2 = toggleItemPrefix(s2);
    expect(spec2).not.toBeNull();
    expect(s2.update(spec2!).state.doc.toString()).toBe("  Alpha\n\n  Beta");
  });

  it("extracts nested Markdown outline from document headings skipping comments and verbatim", () => {
    const doc = [
      "\\section{Introduction}",
      "% \\section{Commented Out}",
      "\\subsection{Motivation}",
      "\\begin{verbatim}",
      "\\section{Inside Verbatim}",
      "\\end{verbatim}",
      "\\subsubsection*{Details}",
      "\\section[Short]{Conclusion}",
    ].join("\n");
    const state = EditorState.create({ doc });
    const out = extractDocumentOutlineMarkdown(state);
    expect(out).toEqual({
      count: 4,
      markdown: ["- Introduction", "  - Motivation", "    - Details", "- Conclusion"].join("\n"),
    });
  });

  it("cycles float placement on enclosing figure/table and deduplicates preamble packages", () => {
    const fig = "\\begin{figure}\n  \\centering\n\\end{figure}";
    let s = EditorState.create({ doc: fig, selection: { anchor: fig.indexOf("\\centering") } });
    s = s.update(cycleFloatPlacement(s)!).state;
    expect(s.doc.toString()).toContain("\\begin{figure}[htbp]");
    s = s.update(cycleFloatPlacement(s)!).state;
    expect(s.doc.toString()).toContain("\\begin{figure}[t]");

    const preamble = [
      "\\documentclass{article}",
      "\\usepackage{amsmath}",
      "\\usepackage[utf8]{inputenc}",
      "\\usepackage{amsmath}",
      "\\usepackage{graphicx}",
      "\\usepackage{graphicx}",
      "\\begin{document}",
      "\\usepackage{amsmath}",
      "\\end{document}",
    ].join("\n");
    const pState = EditorState.create({ doc: preamble });
    const deduped = deduplicateUsepackages(pState)!;
    expect(deduped.removed).toBe(2);
    expect(pState.update(deduped.spec).state.doc.toString()).toBe(
      [
        "\\documentclass{article}",
        "\\usepackage{amsmath}",
        "\\usepackage[utf8]{inputenc}",
        "\\usepackage{graphicx}",
        "\\begin{document}",
        "\\usepackage{amsmath}",
        "\\end{document}",
      ].join("\n"),
    );
  });

  it("wraps selected lines in cases environment and sorts list items asc/desc", () => {
    const selDoc = "  x^2\n  0";
    const sCases = EditorState.create({
      doc: selDoc,
      selection: { anchor: 0, head: selDoc.length },
    });
    expect(sCases.update(insertCasesEnvironment(sCases)!).state.doc.toString()).toBe(
      [
        "  \\begin{cases}",
        "    x^2 & \\text{if } \\dots \\\\",
        "    0 & \\text{otherwise}",
        "  \\end{cases}",
      ].join("\n"),
    );

    const listDoc = [
      "\\begin{itemize}",
      "  \\item Zebra",
      "  \\item Alpha",
      "    continuation line",
      "  \\item Middle",
      "\\end{itemize}",
    ].join("\n");
    const s1 = EditorState.create({
      doc: listDoc,
      selection: { anchor: listDoc.indexOf("Zebra") },
    });
    const asc = s1.update(sortLatexListItems(s1)!).state;
    expect(asc.doc.toString()).toBe(
      [
        "\\begin{itemize}",
        "  \\item Alpha",
        "    continuation line",
        "  \\item Middle",
        "  \\item Zebra",
        "\\end{itemize}",
      ].join("\n"),
    );

    const desc = asc.update(sortLatexListItems(asc)!).state;
    expect(desc.doc.toString()).toBe(
      [
        "\\begin{itemize}",
        "  \\item Zebra",
        "  \\item Middle",
        "  \\item Alpha",
        "    continuation line",
        "\\end{itemize}",
      ].join("\n"),
    );
  });

  it("wraps text in a theorem environment and cycles theorem-like environments", () => {
    const raw = "Every bounded sequence has a convergent subsequence.";
    const s1 = EditorState.create({ doc: raw, selection: { anchor: 0, head: raw.length } });
    const s2 = s1.update(cycleTheoremEnvironment(s1)!).state;
    expect(s2.doc.toString()).toBe(
      "\\begin{theorem}\n  Every bounded sequence has a convergent subsequence.\n\\end{theorem}",
    );

    const inside = EditorState.create({
      doc: s2.doc.toString(),
      selection: { anchor: s2.doc.toString().indexOf("bounded") },
    });
    const s3 = inside.update(cycleTheoremEnvironment(inside)!).state;
    expect(s3.doc.toString()).toContain("\\begin{lemma}");
    expect(s3.doc.toString()).toContain("\\end{lemma}");
  });

  it("extracts unique sorted labels and toggles \\centering inside floats", () => {
    const doc = [
      "\\section{Intro}\\label{sec:intro}",
      "% \\label{sec:ignored}",
      "\\begin{figure}[htbp]",
      "  \\includegraphics{plot.pdf}",
      "  \\label{fig:plot}",
      "\\end{figure}",
    ].join("\n");

    const s1 = EditorState.create({ doc, selection: { anchor: doc.indexOf("plot.pdf") } });
    const labels = extractUniqueLabels(s1)!;
    expect(labels.labels).toEqual(["fig:plot", "sec:intro"]);
    expect(labels.text).toBe("fig:plot, sec:intro");

    const centered = s1.update(toggleFloatCentering(s1)!).state;
    expect(centered.doc.toString()).toContain("\\begin{figure}[htbp]\n  \\centering\n");
    const uncentered = centered.update(toggleFloatCentering(centered)!).state;
    expect(uncentered.doc.toString()).toBe(doc);
  });

  it("cycles enclosing list environment between itemize, enumerate, and description", () => {
    const doc = ["\\begin{itemize}", "  \\item First", "  \\item Second", "\\end{itemize}"].join(
      "\n",
    );
    let s = EditorState.create({ doc, selection: { anchor: doc.indexOf("First") } });
    s = s.update(cycleListEnvironment(s)!).state;
    expect(s.doc.toString()).toBe(
      ["\\begin{enumerate}", "  \\item First", "  \\item Second", "\\end{enumerate}"].join("\n"),
    );
    s = s.update(cycleListEnvironment(s)!).state;
    expect(s.doc.toString()).toBe(
      ["\\begin{description}", "  \\item First", "  \\item Second", "\\end{description}"].join(
        "\n",
      ),
    );
    s = s.update(cycleListEnvironment(s)!).state;
    expect(s.doc.toString()).toBe(doc);
  });

  it("toggles % comments across the entire enclosing environment", () => {
    const doc = [
      "\\begin{document}",
      "  \\begin{figure}[t]",
      "    \\centering",
      "    \\includegraphics{a.pdf}",
      "  \\end{figure}",
      "\\end{document}",
    ].join("\n");

    const s1 = EditorState.create({ doc, selection: { anchor: doc.indexOf("\\centering") } });
    const commented = s1.update(toggleCommentEnvironment(s1)!).state;
    expect(commented.doc.toString()).toBe(
      [
        "\\begin{document}",
        "  % \\begin{figure}[t]",
        "    % \\centering",
        "    % \\includegraphics{a.pdf}",
        "  % \\end{figure}",
        "\\end{document}",
      ].join("\n"),
    );

    const uncommented = commented.update(toggleCommentEnvironment(commented)!).state;
    expect(uncommented.doc.toString()).toBe(doc);
  });
});
