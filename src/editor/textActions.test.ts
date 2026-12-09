import { EditorState } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import {
  alignLatexTable,
  convertOrToggleLatexList,
  convertSlashToFrac,
  convertToLatexQuotes,
  cycleBigOperator,
  cycleBinomCommand,
  cycleBraceAnnotation,
  cycleCiteCommand,
  cycleFracCommand,
  cycleLatexDots,
  cycleMathAccent,
  cycleMathEnvironment,
  cycleMathFont,
  cycleMathMultiply,
  cycleMathRelation,
  cycleMathSpace,
  cycleMatrixEnvironment,
  cycleRefCommand,
  cycleSetOperator,
  cycleTextStyle,
  insertLatexFootnote,
  insertSmartLabel,
  insertTodayDate,
  jumpToMatchingEnv,
  linkifyUrlToLatex,
  selectEnclosingEnv,
  shiftSectionLevel,
  slashMathFunctions,
  sortSelectedLines,
  swapSubSuperscript,
  titleCaseSelection,
  toggleDisplayMathDelimiters,
  toggleDisplayStyle,
  toggleGreekCase,
  toggleInlineMathDelimiters,
  toggleMathLimits,
  toggleMathStyle,
  toggleSqrt,
  toggleStarAtCursor,
  transformLatexCase,
  trimTrailingWhitespace,
  unwrapEnclosingEnv,
  unwrapLatexCommand,
  wrapInEnvironment,
  wrapOrCycleMathText,
} from "./textActions";

describe("editor text actions", () => {
  it("sorts selected lines case-insensitively and preserves surrounding lines", () => {
    const doc =
      "\\usepackage{tikz}\n\\usepackage{amsmath}\n\\usepackage{booktabs}\n\\begin{document}";
    const state = EditorState.create({
      doc,
      selection: { anchor: 0, head: doc.indexOf("\\begin") - 1 },
    });
    const tr = sortSelectedLines(state);
    expect(tr).not.toBeNull();
    const next = state.update(tr!).state;
    expect(next.doc.toString()).toBe(
      "\\usepackage{amsmath}\n\\usepackage{booktabs}\n\\usepackage{tikz}\n\\begin{document}",
    );
  });

  it("trims trailing spaces and tabs across the whole document", () => {
    const state = EditorState.create({ doc: "alpha   \nbeta\t \ngamma" });
    const tr = trimTrailingWhitespace(state);
    expect(tr).not.toBeNull();
    expect(state.update(tr!).state.doc.toString()).toBe("alpha\nbeta\ngamma");
    expect(trimTrailingWhitespace(state.update(tr!).state)).toBeNull();
  });

  it("inserts an ISO YYYY-MM-DD date at the cursor", () => {
    const state = EditorState.create({ doc: "\\date{}", selection: { anchor: 6 } });
    const tr = insertTodayDate(state, new Date(2026, 11, 7));
    expect(tr).not.toBeNull();
    expect(state.update(tr!).state.doc.toString()).toBe("\\date{2026-12-07}");
  });

  it("wraps selected text or inserts an empty LaTeX environment block", () => {
    const empty = EditorState.create({ doc: "", selection: { anchor: 0 } });
    const trEmpty = wrapInEnvironment(empty, "equation*");
    expect(trEmpty).not.toBeNull();
    const nextEmpty = empty.update(trEmpty!).state;
    expect(nextEmpty.doc.toString()).toBe("\\begin{equation*}\n  \n\\end{equation*}");
    expect(nextEmpty.selection.main.head).toBe("\\begin{equation*}\n  ".length);

    const sel = EditorState.create({ doc: "a + b = c\nd = e", selection: { anchor: 0, head: 15 } });
    const trSel = wrapInEnvironment(sel, "align");
    expect(sel.update(trSel!).state.doc.toString()).toBe(
      "\\begin{align}\n  a + b = c\n  d = e\n\\end{align}",
    );
  });

  it("toggles starred sectioning commands and enclosing environments", () => {
    const sec = EditorState.create({ doc: "\\section{Intro}", selection: { anchor: 4 } });
    const secStar = sec.update(toggleStarAtCursor(sec)!).state;
    expect(secStar.doc.toString()).toBe("\\section*{Intro}");
    expect(secStar.update(toggleStarAtCursor(secStar)!).state.doc.toString()).toBe(
      "\\section{Intro}",
    );

    const envDoc = "\\begin{equation}\n  E = mc^2\n\\end{equation}";
    const envState = EditorState.create({
      doc: envDoc,
      selection: { anchor: envDoc.indexOf("mc^2") },
    });
    const envStar = envState.update(toggleStarAtCursor(envState)!).state;
    expect(envStar.doc.toString()).toBe("\\begin{equation*}\n  E = mc^2\n\\end{equation*}");
    expect(envStar.update(toggleStarAtCursor(envStar)!).state.doc.toString()).toBe(envDoc);
  });

  it("switches inline math to display math and back", () => {
    const inline = EditorState.create({
      doc: "We have $a^2 + b^2 = c^2$.",
      selection: { anchor: 12 },
    });
    const display = inline.update(toggleMathStyle(inline)!).state;
    expect(display.doc.toString()).toBe("We have \\[\n  a^2 + b^2 = c^2\n\\].");
    const back = display.update(toggleMathStyle(display)!).state;
    expect(back.doc.toString()).toBe("We have $a^2 + b^2 = c^2$.");
  });

  it("jumps between matching \\begin and \\end environment boundaries", () => {
    const doc = "\\begin{figure}\n  \\begin{center}\n    hi\n  \\end{center}\n\\end{figure}";
    const atBegin = EditorState.create({
      doc,
      selection: { anchor: doc.indexOf("\\begin{center}") },
    });
    const toEnd = atBegin.update(jumpToMatchingEnv(atBegin)!).state;
    expect(toEnd.selection.main.head).toBe(doc.indexOf("\\end{center}"));
    const backToBegin = toEnd.update(jumpToMatchingEnv(toEnd)!).state;
    expect(backToBegin.selection.main.head).toBe(doc.indexOf("\\begin{center}"));
  });

  it("selects the enclosing environment body first and expands to the full block", () => {
    const doc = "\\begin{quote}\n  Hello world\n\\end{quote}";
    const inside = EditorState.create({ doc, selection: { anchor: doc.indexOf("Hello") } });
    const body = inside.update(selectEnclosingEnv(inside)!).state;
    expect(body.sliceDoc(body.selection.main.from, body.selection.main.to)).toBe(
      "\n  Hello world\n",
    );
    const full = body.update(selectEnclosingEnv(body)!).state;
    expect(full.sliceDoc(full.selection.main.from, full.selection.main.to)).toBe(doc);
  });

  it("converts straight and curly quotes to LaTeX quotes while keeping escaped umlauts", () => {
    const doc = 'He said "hello" about M\\"uller and “world”.';
    const state = EditorState.create({ doc, selection: { anchor: 5 } });
    const next = state.update(convertToLatexQuotes(state)!).state;
    expect(next.doc.toString()).toBe("He said ``hello'' about M\\\"uller and ``world''.");
  });

  it("transforms selected text to Title Case while preserving LaTeX commands", () => {
    const doc = "an introduction to \\LaTeX and the art of typesetting";
    const state = EditorState.create({ doc, selection: { anchor: 0, head: doc.length } });
    const next = state.update(titleCaseSelection(state)!).state;
    expect(next.doc.toString()).toBe("An Introduction to \\LaTeX and the Art of Typesetting");
  });

  it("aligns LaTeX table columns by & while preserving rules and indentation", () => {
    const doc = [
      "\\begin{tabular}{llr}",
      "  \\toprule",
      "  Method & Accuracy & Time \\\\",
      "  \\midrule",
      "  Baseline & 84.2\\% & 12s \\\\",
      "  Tinteiro FastTeX & 99.1\\% & 0.1s \\\\",
      "  \\bottomrule",
      "\\end{tabular}",
    ].join("\n");
    const state = EditorState.create({ doc, selection: { anchor: doc.indexOf("Baseline") } });
    const next = state.update(alignLatexTable(state)!).state;
    expect(next.doc.toString()).toBe(
      [
        "\\begin{tabular}{llr}",
        "  \\toprule",
        "  Method           & Accuracy & Time \\\\",
        "  \\midrule",
        "  Baseline         & 84.2\\%   & 12s \\\\",
        "  Tinteiro FastTeX & 99.1\\%   & 0.1s \\\\",
        "  \\bottomrule",
        "\\end{tabular}",
      ].join("\n"),
    );
    expect(alignLatexTable(next)).toBeNull();
  });

  it("generates smart \\label{prefix:slug} for sections, captioned figures, and equations", () => {
    const sec = EditorState.create({
      doc: "\\section{Introducción a la Física}",
      selection: { anchor: 10 },
    });
    expect(sec.update(insertSmartLabel(sec)!).state.doc.toString()).toBe(
      "\\section{Introducción a la Física}\n\\label{sec:introduccion-a-la-fisica}",
    );

    const figDoc = "\\begin{figure}\n  \\caption{Latency Over Time}\n  \n\\end{figure}";
    const figState = EditorState.create({
      doc: figDoc,
      selection: { anchor: figDoc.indexOf("\n\\end") },
    });
    expect(figState.update(insertSmartLabel(figState)!).state.doc.toString()).toContain(
      "\\label{fig:latency-over-time}",
    );

    const eqDoc = "\\begin{equation}\n  x = 1\n  \n\\end{equation}";
    const eqState = EditorState.create({
      doc: eqDoc,
      selection: { anchor: eqDoc.indexOf("\n\\end") },
    });
    const eqNext = eqState.update(insertSmartLabel(eqState)!).state;
    expect(eqNext.doc.toString()).toContain("\\label{eq:}");
    expect(eqNext.doc.sliceString(eqNext.selection.main.head, eqNext.selection.main.head + 1)).toBe(
      "}",
    );
  });

  it("unwraps an enclosing LaTeX environment and outdents its body, skipping document", () => {
    const doc = "\\begin{center}\n  Hello\n  World\n\\end{center}";
    const state = EditorState.create({ doc, selection: { anchor: doc.indexOf("Hello") } });
    const next = state.update(unwrapEnclosingEnv(state)!).state;
    expect(next.doc.toString()).toBe("Hello\nWorld");

    const root = EditorState.create({
      doc: "\\begin{document}\n  Body\n\\end{document}",
      selection: { anchor: 20 },
    });
    expect(unwrapEnclosingEnv(root)).toBeNull();
  });

  it("promotes and demotes LaTeX section levels across selections while preserving stars", () => {
    const doc = "\\subsection*[Short]{Intro}\nText\n\\subsubsection{Details}";
    const state = EditorState.create({ doc, selection: { anchor: 0, head: doc.length } });
    const promoted = state.update(shiftSectionLevel(state, -1)!).state;
    expect(promoted.doc.toString()).toBe("\\section*[Short]{Intro}\nText\n\\subsection{Details}");

    const demoted = promoted.update(shiftSectionLevel(promoted, 1)!).state;
    expect(demoted.doc.toString()).toBe(doc);

    const atTop = EditorState.create({ doc: "\\part{One}", selection: { anchor: 2 } });
    expect(shiftSectionLevel(atTop, -1)).toBeNull();
  });

  it("converts lines to a LaTeX list and toggles itemize/enumerate when inside a list", () => {
    const doc = "  - First item\n  - Second item\n  3. Third item";
    const state = EditorState.create({ doc, selection: { anchor: 0, head: doc.length } });
    const listState = state.update(convertOrToggleLatexList(state)!).state;
    expect(listState.doc.toString()).toBe(
      "  \\begin{itemize}\n    \\item First item\n    \\item Second item\n    \\item Third item\n  \\end{itemize}",
    );

    const insideCursor = EditorState.create({
      doc: listState.doc.toString(),
      selection: { anchor: listState.doc.toString().indexOf("Second") },
    });
    const toggled = insideCursor.update(convertOrToggleLatexList(insideCursor)!).state;
    expect(toggled.doc.toString()).toContain("\\begin{enumerate}");
    expect(toggled.doc.toString()).toContain("\\end{enumerate}");
  });

  it("cycles display math environments preserving stars and upgrades \\[...\\] to equation", () => {
    let state = EditorState.create({
      doc: "\\begin{equation*}\n  x = 1\n\\end{equation*}",
      selection: { anchor: 20 },
    });
    for (const expected of ["align*", "gather*", "multline*", "equation*"]) {
      state = state.update(cycleMathEnvironment(state)!).state;
      expect(state.doc.toString()).toBe(`\\begin{${expected}}\n  x = 1\n\\end{${expected}}`);
      state = EditorState.create({
        doc: state.doc.toString(),
        selection: { anchor: state.doc.toString().indexOf("x = 1") },
      });
    }

    const bracket = EditorState.create({ doc: "\\[ E = mc^2 \\]", selection: { anchor: 5 } });
    const upgraded = bracket.update(cycleMathEnvironment(bracket)!).state;
    expect(upgraded.doc.toString()).toBe("\\begin{equation}\n  E = mc^2\n\\end{equation}");
  });

  it("converts slash fractions to \\frac{...}{...} and transforms case preserving LaTeX commands", () => {
    const expr = "$(a + b)/(c + d)$";
    const s1 = EditorState.create({ doc: expr, selection: { anchor: 1, head: expr.length - 1 } });
    const f1 = s1.update(convertSlashToFrac(s1)!).state;
    expect(f1.doc.toString()).toBe("$\\frac{a + b}{c + d}$");

    const inline = "$x + 1/2$";
    const s2 = EditorState.create({ doc: inline, selection: { anchor: inline.indexOf("/") } });
    const f2 = s2.update(convertSlashToFrac(s2)!).state;
    expect(f2.doc.toString()).toBe("$x + \\frac{1}{2}$");

    const prose = "\\textbf{Hello} \\LaTeX world";
    const s3 = EditorState.create({ doc: prose, selection: { anchor: 0, head: prose.length } });
    const upper = s3.update(transformLatexCase(s3, "upper")!).state;
    expect(upper.doc.toString()).toBe("\\textbf{HELLO} \\LaTeX WORLD");
    const lower = upper.update(transformLatexCase(upper, "lower")!).state;
    expect(lower.doc.toString()).toBe("\\textbf{hello} \\LaTeX world");
  });

  it("unwraps the innermost enclosing LaTeX command while skipping structural commands", () => {
    const nested = "\\textbf{hello \\emph{world}}";
    const s1 = EditorState.create({ doc: nested, selection: { anchor: nested.indexOf("world") } });
    const u1 = s1.update(unwrapLatexCommand(s1)!).state;
    expect(u1.doc.toString()).toBe("\\textbf{hello world}");

    const u2 = u1.update(unwrapLatexCommand(u1)!).state;
    expect(u2.doc.toString()).toBe("hello world");

    const multiArg = "See \\textcolor{red}{important note} here.";
    const s3 = EditorState.create({
      doc: multiArg,
      selection: { anchor: multiArg.indexOf("important") },
    });
    const u3 = s3.update(unwrapLatexCommand(s3)!).state;
    expect(u3.doc.toString()).toBe("See important note here.");

    const structural = "\\begin{itemize}";
    const s4 = EditorState.create({ doc: structural, selection: { anchor: 9 } });
    expect(unwrapLatexCommand(s4)).toBeNull();
  });

  it("cycles matrix environments preserving stars and toggles inline math delimiters", () => {
    let state = EditorState.create({
      doc: "\\begin{pmatrix*}\n  1 & 0 \\\\\n  0 & 1\n\\end{pmatrix*}",
      selection: { anchor: 20 },
    });
    for (const expected of [
      "bmatrix*",
      "Bmatrix*",
      "vmatrix*",
      "Vmatrix*",
      "matrix*",
      "pmatrix*",
    ]) {
      state = state.update(cycleMatrixEnvironment(state)!).state;
      expect(state.doc.toString()).toBe(
        `\\begin{${expected}}\n  1 & 0 \\\\\n  0 & 1\n\\end{${expected}}`,
      );
      state = EditorState.create({
        doc: state.doc.toString(),
        selection: { anchor: state.doc.toString().indexOf("1 & 0") },
      });
    }

    const dollar = EditorState.create({ doc: "Let $x + 1$ be real.", selection: { anchor: 6 } });
    const paren = dollar.update(toggleInlineMathDelimiters(dollar)!).state;
    expect(paren.doc.toString()).toBe("Let \\(x + 1\\) be real.");

    const backState = EditorState.create({
      doc: paren.doc.toString(),
      selection: { anchor: paren.doc.toString().indexOf("x + 1") },
    });
    const back = backState.update(toggleInlineMathDelimiters(backState)!).state;
    expect(back.doc.toString()).toBe("Let $x + 1$ be real.");
  });

  it("cycles \\cite and \\ref command variants at the cursor preserving options and keys", () => {
    let citeState = EditorState.create({
      doc: "As shown in \\cite[p. 42]{smith2024}.",
      selection: { anchor: 26 },
    });
    for (const expected of ["citep", "citet", "parencite", "textcite", "autocite", "cite"]) {
      citeState = citeState.update(cycleCiteCommand(citeState)!).state;
      expect(citeState.doc.toString()).toBe(`As shown in \\${expected}[p. 42]{smith2024}.`);
    }

    let refState = EditorState.create({
      doc: "See \\ref{eq:main}.",
      selection: { anchor: 10 },
    });
    for (const expected of ["eqref", "cref", "Cref", "autoref", "pageref", "ref"]) {
      refState = refState.update(cycleRefCommand(refState)!).state;
      expect(refState.doc.toString()).toBe(`See \\${expected}{eq:main}.`);
    }
  });

  it("swaps adjacent math subscripts/superscripts and inserts LaTeX footnotes", () => {
    const math = "$\\sum_{i=1}^{\\infty} x_i^2$";
    const s1 = EditorState.create({ doc: math, selection: { anchor: math.indexOf("i=1") } });
    const swapped1 = s1.update(swapSubSuperscript(s1)!).state;
    expect(swapped1.doc.toString()).toBe("$\\sum^{\\infty}_{i=1} x_i^2$");

    const s2 = EditorState.create({ doc: math, selection: { anchor: math.indexOf("^2") } });
    const swapped2 = s2.update(swapSubSuperscript(s2)!).state;
    expect(swapped2.doc.toString()).toBe("$\\sum_{i=1}^{\\infty} x^2_i$");

    const fnEmpty = EditorState.create({ doc: "Note.", selection: { anchor: 4 } });
    const ins1 = fnEmpty.update(insertLatexFootnote(fnEmpty)!).state;
    expect(ins1.doc.toString()).toBe("Note\\footnote{}.");
    expect(ins1.selection.main.head).toBe(14);

    const fnSel = EditorState.create({
      doc: "See details",
      selection: { anchor: 4, head: 11 },
    });
    const ins2 = fnSel.update(insertLatexFootnote(fnSel)!).state;
    expect(ins2.doc.toString()).toBe("See \\footnote{details}");
  });

  it("wraps/cycles \\text/\\mathrm/\\operatorname and auto-slashes bare math functions", () => {
    let s = EditorState.create({ doc: "$x_max$", selection: { anchor: 3, head: 6 } });
    s = s.update(wrapOrCycleMathText(s)!).state;
    expect(s.doc.toString()).toBe("$x_\\text{max}$");
    s = s.update(wrapOrCycleMathText(s)!).state;
    expect(s.doc.toString()).toBe("$x_\\mathrm{max}$");
    s = s.update(wrapOrCycleMathText(s)!).state;
    expect(s.doc.toString()).toBe("$x_\\operatorname{max}$");

    const mathDoc = "$lim_{x \\to 0} sin(x)/x + \\cos(x) + \\text{max value} + log(n)$";
    const mState = EditorState.create({ doc: mathDoc, selection: { anchor: 5 } });
    const slashed = mState.update(slashMathFunctions(mState)!).state;
    expect(slashed.doc.toString()).toBe(
      "$\\lim_{x \\to 0} \\sin(x)/x + \\cos(x) + \\text{max value} + \\log(n)$",
    );
  });

  it("cycles math font styles and converts/toggles math multiplication operators", () => {
    let s = EditorState.create({ doc: "$R$", selection: { anchor: 1, head: 2 } });
    for (const expected of [
      "mathbf",
      "mathcal",
      "mathbb",
      "mathfrak",
      "mathsf",
      "mathtt",
      "boldsymbol",
    ]) {
      s = s.update(cycleMathFont(s)!).state;
      expect(s.doc.toString()).toBe(`$\\${expected}{R}$`);
    }

    const eq = "$a * b + x^* * y$";
    const m1 = EditorState.create({ doc: eq, selection: { anchor: 4 } });
    const cdot = m1.update(cycleMathMultiply(m1)!).state;
    expect(cdot.doc.toString()).toBe("$a \\cdot b + x^* \\cdot y$");

    const m2 = EditorState.create({ doc: cdot.doc.toString(), selection: { anchor: 4 } });
    const times = m2.update(cycleMathMultiply(m2)!).state;
    expect(times.doc.toString()).toBe("$a \\times b + x^* \\times y$");

    const m3 = EditorState.create({ doc: times.doc.toString(), selection: { anchor: 4 } });
    const back = m3.update(cycleMathMultiply(m3)!).state;
    expect(back.doc.toString()).toBe("$a \\cdot b + x^* \\cdot y$");
  });

  it("linkifies plain URLs, toggles \\url <-> \\href, and cycles text styles", () => {
    const doc = "Visit https://example.org/docs.";
    const s1 = EditorState.create({ doc, selection: { anchor: doc.indexOf("example") } });
    const urlized = s1.update(linkifyUrlToLatex(s1)!).state;
    expect(urlized.doc.toString()).toBe("Visit \\url{https://example.org/docs}.");

    const s2 = EditorState.create({
      doc: urlized.doc.toString(),
      selection: { anchor: urlized.doc.toString().indexOf("example") },
    });
    const hrefed = s2.update(linkifyUrlToLatex(s2)!).state;
    expect(hrefed.doc.toString()).toBe("Visit \\href{https://example.org/docs}{link}.");

    const s3 = EditorState.create({
      doc: hrefed.doc.toString(),
      selection: { anchor: hrefed.doc.toString().indexOf("example") },
    });
    const backUrl = s3.update(linkifyUrlToLatex(s3)!).state;
    expect(backUrl.doc.toString()).toBe("Visit \\url{https://example.org/docs}.");

    let st = EditorState.create({ doc: "important", selection: { anchor: 0, head: 9 } });
    for (const expected of ["emph", "textbf", "textit", "texttt", "underline", "textsc", "emph"]) {
      st = st.update(cycleTextStyle(st)!).state;
      expect(st.doc.toString()).toBe(`\\${expected}{important}`);
    }
  });

  it("upgrades/cycles math relations and arrows and toggles \\displaystyle in inline math", () => {
    let s = EditorState.create({ doc: "$a <= b$", selection: { anchor: 4 } });
    s = s.update(cycleMathRelation(s)!).state;
    expect(s.doc.toString()).toBe("$a \\le b$");
    s = s.update(cycleMathRelation(s)!).state;
    expect(s.doc.toString()).toBe("$a \\ge b$");

    let arr = EditorState.create({ doc: "$x -> y$", selection: { anchor: 4 } });
    arr = arr.update(cycleMathRelation(arr)!).state;
    expect(arr.doc.toString()).toBe("$x \\to y$");
    arr = arr.update(cycleMathRelation(arr)!).state;
    expect(arr.doc.toString()).toBe("$x \\Rightarrow y$");

    const sum = EditorState.create({ doc: "$\\sum_{i=1}^n i$", selection: { anchor: 5 } });
    const withDs = sum.update(toggleDisplayStyle(sum)!).state;
    expect(withDs.doc.toString()).toBe("$\\displaystyle \\sum_{i=1}^n i$");
    const withoutDs = withDs.update(toggleDisplayStyle(withDs)!).state;
    expect(withoutDs.doc.toString()).toBe("$\\sum_{i=1}^n i$");
  });

  it("wraps or cycles math accents and cycles big math operators", () => {
    let acc = EditorState.create({ doc: "$x$", selection: { anchor: 1, head: 2 } });
    acc = acc.update(cycleMathAccent(acc)!).state;
    expect(acc.doc.toString()).toBe("$\\hat{x}$");
    acc = acc.update(cycleMathAccent(acc)!).state;
    expect(acc.doc.toString()).toBe("$\\tilde{x}$");
    acc = EditorState.create({ doc: "$\\bar{y}$", selection: { anchor: 6 } });
    acc = acc.update(cycleMathAccent(acc)!).state;
    expect(acc.doc.toString()).toBe("$\\vec{y}$");

    let op = EditorState.create({ doc: "$\\sum_{i=1}^n x_i$", selection: { anchor: 3 } });
    op = op.update(cycleBigOperator(op)!).state;
    expect(op.doc.toString()).toBe("$\\prod_{i=1}^n x_i$");
    op = op.update(cycleBigOperator(op)!).state;
    expect(op.doc.toString()).toBe("$\\int_{i=1}^n x_i$");

    const blank = EditorState.create({ doc: "$$", selection: { anchor: 1 } });
    expect(blank.update(cycleBigOperator(blank)!).state.doc.toString()).toBe("$\\sum_{i=1}^{n}$");
  });

  it("cycles LaTeX ellipsis macros and toggles display math delimiters", () => {
    let d = EditorState.create({ doc: "$a_1 + ... + a_n$", selection: { anchor: 9 } });
    d = d.update(cycleLatexDots(d)!).state;
    expect(d.doc.toString()).toBe("$a_1 + \\dots + a_n$");
    d = d.update(cycleLatexDots(d)!).state;
    expect(d.doc.toString()).toBe("$a_1 + \\cdots + a_n$");
    d = d.update(cycleLatexDots(d)!).state;
    expect(d.doc.toString()).toBe("$a_1 + \\ldots + a_n$");

    let m = EditorState.create({ doc: "$$E = mc^2$$", selection: { anchor: 5 } });
    m = m.update(toggleDisplayMathDelimiters(m)!).state;
    expect(m.doc.toString()).toBe("\\[E = mc^2\\]");
    m = m.update(toggleDisplayMathDelimiters(m)!).state;
    expect(m.doc.toString()).toBe("$$E = mc^2$$");
  });

  it("cycles set/logic operators and wraps or cycles \\sqrt", () => {
    let s = EditorState.create({ doc: "$x \\in A$", selection: { anchor: 5 } });
    s = s.update(cycleSetOperator(s)!).state;
    expect(s.doc.toString()).toBe("$x \\notin A$");
    s = s.update(cycleSetOperator(s)!).state;
    expect(s.doc.toString()).toBe("$x \\subset A$");

    let l = EditorState.create({ doc: "$\\forall x$", selection: { anchor: 4 } });
    l = l.update(cycleSetOperator(l)!).state;
    expect(l.doc.toString()).toBe("$\\exists x$");

    let r = EditorState.create({ doc: "$x + 1$", selection: { anchor: 1, head: 6 } });
    r = r.update(toggleSqrt(r)!).state;
    expect(r.doc.toString()).toBe("$\\sqrt{x + 1}$");
    r = r.update(toggleSqrt(r)!).state;
    expect(r.doc.toString()).toBe("$\\sqrt[n]{x + 1}$");
    r = r.update(toggleSqrt(r)!).state;
    expect(r.doc.toString()).toBe("$x + 1$");
  });

  it("cycles LaTeX math spacing commands and toggles Greek letter variants", () => {
    let sp = EditorState.create({ doc: "$\\int f(x)dx$", selection: { anchor: 10 } });
    sp = sp.update(cycleMathSpace(sp)!).state;
    expect(sp.doc.toString()).toBe("$\\int f(x)\\,dx$");
    sp = sp.update(cycleMathSpace(sp)!).state;
    expect(sp.doc.toString()).toBe("$\\int f(x)\\:dx$");
    sp = sp.update(cycleMathSpace(sp)!).state;
    expect(sp.doc.toString()).toBe("$\\int f(x)\\;dx$");
    sp = sp.update(cycleMathSpace(sp)!).state;
    expect(sp.doc.toString()).toBe("$\\int f(x)\\quad dx$");

    let g = EditorState.create({ doc: "$\\delta + \\epsilon$", selection: { anchor: 3 } });
    g = g.update(toggleGreekCase(g)!).state;
    expect(g.doc.toString()).toBe("$\\Delta + \\epsilon$");
    g = EditorState.create({ doc: "$\\phi$", selection: { anchor: 3 } });
    g = g.update(toggleGreekCase(g)!).state;
    expect(g.doc.toString()).toBe("$\\Phi$");
    g = g.update(toggleGreekCase(g)!).state;
    expect(g.doc.toString()).toBe("$\\varphi$");
  });

  it("toggles \\limits/\\nolimits on big operators and cycles fraction commands", () => {
    let lim = EditorState.create({ doc: "$\\sum_{i=1}^n x_i$", selection: { anchor: 3 } });
    lim = lim.update(toggleMathLimits(lim)!).state;
    expect(lim.doc.toString()).toBe("$\\sum\\limits_{i=1}^n x_i$");
    lim = lim.update(toggleMathLimits(lim)!).state;
    expect(lim.doc.toString()).toBe("$\\sum\\nolimits_{i=1}^n x_i$");
    lim = lim.update(toggleMathLimits(lim)!).state;
    expect(lim.doc.toString()).toBe("$\\sum_{i=1}^n x_i$");

    // Cursor inside nested fraction numerator still cycles innermost fraction
    let fr = EditorState.create({
      doc: "$\\frac{1}{\\frac{a_{1}}{b}}$",
      selection: { anchor: 18 },
    });
    fr = fr.update(cycleFracCommand(fr)!).state;
    expect(fr.doc.toString()).toBe("$\\frac{1}{\\dfrac{a_{1}}{b}}$");
    fr = fr.update(cycleFracCommand(fr)!).state;
    expect(fr.doc.toString()).toBe("$\\frac{1}{\\tfrac{a_{1}}{b}}$");
    fr = fr.update(cycleFracCommand(fr)!).state;
    expect(fr.doc.toString()).toBe("$\\frac{1}{\\cfrac{a_{1}}{b}}$");
    fr = fr.update(cycleFracCommand(fr)!).state;
    expect(fr.doc.toString()).toBe("$\\frac{1}{\\frac{a_{1}}{b}}$");
  });

  it("cycles binomial commands and wraps/cycles horizontal brace annotations", () => {
    let b = EditorState.create({ doc: "$\\binom{n}{k}$", selection: { anchor: 9 } });
    b = b.update(cycleBinomCommand(b)!).state;
    expect(b.doc.toString()).toBe("$\\dbinom{n}{k}$");
    b = b.update(cycleBinomCommand(b)!).state;
    expect(b.doc.toString()).toBe("$\\tbinom{n}{k}$");
    b = b.update(cycleBinomCommand(b)!).state;
    expect(b.doc.toString()).toBe("$\\binom{n}{k}$");

    let a = EditorState.create({ doc: "$x + y$", selection: { anchor: 1, head: 6 } });
    a = a.update(cycleBraceAnnotation(a)!).state;
    expect(a.doc.toString()).toBe("$\\overbrace{x + y}$");
    a = a.update(cycleBraceAnnotation(a)!).state;
    expect(a.doc.toString()).toBe("$\\underbrace{x + y}$");
    a = a.update(cycleBraceAnnotation(a)!).state;
    expect(a.doc.toString()).toBe("$\\overline{x + y}$");
    a = a.update(cycleBraceAnnotation(a)!).state;
    expect(a.doc.toString()).toBe("$\\underline{x + y}$");
    a = a.update(cycleBraceAnnotation(a)!).state;
    expect(a.doc.toString()).toBe("$x + y$");
  });
});
