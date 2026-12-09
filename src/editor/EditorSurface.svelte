<script lang="ts">
  import { ChangeSet, EditorState } from "@codemirror/state";
  import { foldAll, foldedRanges, unfoldAll, unfoldEffect } from "@codemirror/language";
  import { openSearchPanel } from "@codemirror/search";
  import { EditorView, closeHoverTooltips } from "@codemirror/view";
  import { onMount, untrack } from "svelte";
  import { t, type Key } from "../i18n/index.svelte";
  import { spellCheck } from "../ipc/editor";
  import { createFile, readFile, saveBinary, writeFile } from "../ipc/files";
  import { build } from "../state/compile.svelte";
  import { isCollabReadOnly, publishCursor, remotePeers } from "../state/collab.svelte";
  import type { Buffer } from "../state/editor.svelte";
  import { promptText, showError, showNotice } from "../state/feedback.svelte";
  import { layout } from "../state/layout.svelte";
  import { projectIndex } from "../state/index.svelte";
  import { reloadTree } from "../state/session.svelte";
  import { spell } from "../state/spelling.svelte";
  import { setRemotePeers } from "./collabCursors";
  import { latexAccentsToUnicode, unicodeToLatexAccents } from "./accentActions";
  import {
    deduplicateBibtexEntries,
    extractUniqueCiteKeys,
    formatAndSortBibtex,
    normalizeBibtexDoi,
    normalizeBibtexMonths,
    normalizeBibtexPages,
    protectBibtexAcronyms,
    sortCitationKeys,
    stripBibtexUrlWhenDoi,
    stripNoisyBibtexFields,
  } from "./bibtexActions";
  import { cycleLatexDelimiters } from "./delimActions";
  import { normalizeExtractPath, suggestExtractPath } from "./extractActions";
  import { convertMarkdownToLatex } from "./markdownToLatex";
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
    toggleCommentEnvironment,
    toggleFloatCentering,
    toggleItemPrefix,
  } from "./paragraphActions";
  import {
    clearLatexTableCell,
    convertCsvToLatexTable,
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
  import { applyFormat, type FormatAction } from "./format";
  import { figureTemplate, insertSnippet, safeFigurePath } from "./insert";
  import { findDuplicateLabels, findUnresolvedRefs, setUnresolvedRefs } from "./refDiagnostics";
  import { findLabelKeyAt, renameLatexLabelInState } from "./renameLabel";
  import { setMisspellings } from "./spelling";
  import { editing, editingExtensions, phrases, setFoldLines, visual, wrapping } from "./setup";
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
  import { visualModeExtension } from "./visualMode";
  import { countLatexStats, stripLatexToPlainText, type LatexStats } from "./wordCount";

  import { markersFor, setCompileMarkers } from "./compileGutter";

  export interface EditorStatus {
    line: number;
    col: number;
    selected: number;
    stats: LatexStats;
  }

  let {
    buffer,
    visualMode = false,
    onstatus,
  }: {
    buffer: Buffer;
    visualMode?: boolean;
    onstatus?: (status: EditorStatus) => void;
  } = $props();
  let host: HTMLDivElement;
  let view = $state.raw<EditorView>();
  let dragging = $state(false);

  const labels = {
    Find: "cm.find",
    Replace: "cm.replaceInput",
    next: "cm.next",
    previous: "cm.previous",
    all: "cm.all",
    "match case": "cm.matchCase",
    regexp: "cm.regexp",
    "by word": "cm.byWord",
    replace: "cm.replace",
    "replace all": "cm.replaceAll",
    close: "cm.close",
    "Go to line": "cm.goto",
    go: "cm.go",
    "current match": "cm.current",
    "on line": "cm.onLine",
    "replaced $ matches": "cm.replaced",
    "replaced match on line $": "cm.replacedOnLine",
    "folded code": "cm.folded",
    unfold: "cm.unfold",
    "Fold line": "cm.foldLine",
    "Unfold line": "cm.unfoldLine",
    "Folded lines": "cm.foldedLines",
    "Unfolded lines": "cm.unfoldedLines",
    to: "cm.to",
  } satisfies Record<string, Key>;

  onMount(() => {
    const mounted = buffer;
    let cachedStats = countLatexStats(mounted.state.doc.toString());
    let statsTimer: ReturnType<typeof setTimeout> | undefined;

    const emitStatus = (state: EditorState, recount: boolean) => {
      if (!onstatus) return;
      const sel = state.selection.main;
      const lineInfo = state.doc.lineAt(sel.head);
      const line = lineInfo.number;
      const col = sel.head - lineInfo.from + 1;
      const selected = Math.abs(sel.to - sel.from);
      if (recount) {
        clearTimeout(statsTimer);
        statsTimer = setTimeout(() => {
          cachedStats = countLatexStats(state.doc.toString());
          onstatus({ line, col, selected, stats: cachedStats });
        }, 180);
      }
      onstatus({ line, col, selected, stats: cachedStats });
    };

    const current = new EditorView({
      state: mounted.state,
      parent: host,
      dispatchTransactions(transactions, target) {
        target.update(transactions);
        mounted.update(target.state);
        const docChanged = transactions.some((tr) => tr.docChanged);
        const selChanged = transactions.some((tr) => tr.selection);
        if (selChanged || docChanged) {
          const sel = target.state.selection.main;
          publishCursor(mounted.path, sel.head, sel.anchor);
          emitStatus(target.state, docChanged);
        }
      },
    });
    view = current;
    emitStatus(current.state, false);
    mounted.publishFolds = (lines) => current.dispatch({ effects: setFoldLines.of(lines) });
    mounted.publishReload = () => {
      const before = current.state.doc.length;
      const after = mounted.state.doc.length;
      const snapshot = current.scrollSnapshot();
      // Keep the viewport at the same document offset and clamp it if the file became shorter.
      const offsetMap = ChangeSet.of(
        {
          from: Math.min(before, after),
          to: before,
          insert: after > before ? mounted.state.doc.slice(before) : "",
        },
        before,
      );
      current.setState(mounted.state);
      refreshMarkers(
        current,
        build.diagnostics.filter(({ file }) => file === mounted.path),
      );
      const scroll = snapshot.map(offsetMap);
      if (scroll) current.dispatch({ effects: scroll });
    };
    current.scrollDOM.scrollTop = mounted.scroll.top;
    current.scrollDOM.scrollLeft = mounted.scroll.left;
    current.focus();

    const onPaste = (event: ClipboardEvent) => {
      if (mounted.readOnly || !/\.(tex|ltx)$/i.test(mounted.path)) return;
      const items = event.clipboardData?.items;
      if (!items) return;
      const imageItem = Array.from(items).find(
        (item) =>
          item.kind === "file" &&
          (item.type === "image/png" || item.type === "image/jpeg" || item.type === "image/webp"),
      );
      if (!imageItem) return;
      const file = imageItem.getAsFile();
      if (!file) return;
      event.preventDefault();
      const ext = file.type === "image/jpeg" ? "jpg" : file.type === "image/webp" ? "webp" : "png";
      const now = new Date();
      const stamp = `${now.getFullYear()}${String(now.getMonth() + 1).padStart(2, "0")}${String(now.getDate()).padStart(2, "0")}-${String(now.getHours()).padStart(2, "0")}${String(now.getMinutes()).padStart(2, "0")}${String(now.getSeconds()).padStart(2, "0")}`;
      const suffix = Math.random().toString(36).slice(2, 6);
      const rel = `figures/pasted-${stamp}-${suffix}.${ext}`;
      void file
        .arrayBuffer()
        .then((buf) => saveBinary(mounted.project, rel, new Uint8Array(buf)))
        .then(() => {
          void reloadTree();
          if (view === current) {
            const { from, to } = current.state.selection.main;
            const caption = current.state.doc.sliceString(from, to);
            insertSnippet(current, figureTemplate(rel, caption), "graphicx");
          }
        })
        .catch((error: unknown) => showError(error));
    };
    host.addEventListener("paste", onPaste);

    let dragDepth = 0;
    const hasFiles = (event: DragEvent) =>
      !mounted.readOnly &&
      /\.(tex|ltx)$/i.test(mounted.path) &&
      Array.from(event.dataTransfer?.types ?? []).includes("Files");

    const onDragEnter = (event: DragEvent) => {
      if (!hasFiles(event)) return;
      event.preventDefault();
      dragDepth += 1;
      dragging = true;
    };

    const onDragOver = (event: DragEvent) => {
      if (!hasFiles(event)) return;
      event.preventDefault();
      if (event.dataTransfer) event.dataTransfer.dropEffect = "copy";
    };

    const onDragLeave = () => {
      if (dragDepth <= 0) return;
      dragDepth -= 1;
      if (dragDepth === 0) dragging = false;
    };

    const onDrop = (event: DragEvent) => {
      dragDepth = 0;
      dragging = false;
      if (!hasFiles(event)) return;
      const dropped = Array.from(event.dataTransfer?.files ?? []);
      const targets = dropped
        .map((file) => {
          const suffix = Math.random().toString(36).slice(2, 6);
          const rel = safeFigurePath(file.name, file.type, suffix);
          return rel ? { file, rel } : null;
        })
        .filter((item): item is { file: File; rel: string } => item !== null);
      if (!targets.length) return;
      event.preventDefault();
      const dropPos = current.posAtCoords({ x: event.clientX, y: event.clientY });
      if (dropPos !== null) {
        current.dispatch({ selection: { anchor: dropPos } });
      }
      void (async () => {
        try {
          for (const { file, rel } of targets) {
            const buf = await file.arrayBuffer();
            await saveBinary(mounted.project, rel, new Uint8Array(buf));
            if (view === current) {
              const caption = file.name.replace(/\.[^.]+$/, "");
              insertSnippet(current, figureTemplate(rel, caption), "graphicx");
            }
          }
          void reloadTree();
        } catch (error: unknown) {
          showError(error);
        }
      })();
    };

    host.addEventListener("dragenter", onDragEnter);
    host.addEventListener("dragover", onDragOver);
    host.addEventListener("dragleave", onDragLeave);
    host.addEventListener("drop", onDrop);

    return () => {
      clearTimeout(statsTimer);
      host.removeEventListener("paste", onPaste);
      host.removeEventListener("dragenter", onDragEnter);
      host.removeEventListener("dragover", onDragOver);
      host.removeEventListener("dragleave", onDragLeave);
      host.removeEventListener("drop", onDrop);
      mounted.publishFolds = undefined;
      mounted.publishReload = undefined;
      mounted.scroll.top = current.scrollDOM.scrollTop;
      mounted.scroll.left = current.scrollDOM.scrollLeft;
      current.destroy();
    };
  });

  $effect(() => {
    const enabled = visualMode && /\.(tex|ltx)$/i.test(buffer.path);
    view?.dispatch({
      effects: visual.reconfigure(enabled ? visualModeExtension() : []),
    });
  });

  $effect(() => {
    view?.dispatch({
      effects: wrapping.reconfigure(layout.wrap ? EditorView.lineWrapping : []),
    });
  });

  $effect(() => {
    view?.dispatch({
      effects: editing.reconfigure(
        editingExtensions(buffer.readOnly || buffer.locked || isCollabReadOnly()),
      ),
    });
  });

  $effect(() => {
    const target = view;
    const peersForFile = [...remotePeers.values()].filter((p) => p.file === buffer.path);
    if (target) untrack(() => target.dispatch({ effects: setRemotePeers.of(peersForFile) }));
  });

  $effect(() => {
    const messages = Object.fromEntries(
      Object.entries(labels).map(([name, key]) => [name, t(key)]),
    );
    view?.dispatch({
      effects: phrases.reconfigure(EditorState.phrases.of(messages)),
    });
  });

  $effect(() => {
    const diagnostics = build.diagnostics.filter(({ file }) => file === buffer.path);
    const target = view;
    if (target) untrack(() => refreshMarkers(target, diagnostics));
  });

  $effect(() => {
    const target = view;
    if (!target || !/\.(tex|ltx)$/i.test(buffer.path)) return;
    const doc = buffer.indexText;
    const language = spell.language;
    void spell.revision;
    untrack(() => target.dispatch({ effects: [setMisspellings.of([]), closeHoverTooltips] }));
    if (!language || !spell.available || spell.project !== buffer.project) {
      return;
    }
    let active = true;
    const timer = setTimeout(() => {
      void spellCheck(buffer.project, language, doc.toString())
        .then((items) => {
          if (active && target.state.doc === doc)
            target.dispatch({ effects: setMisspellings.of(items) });
        })
        .catch((error: unknown) => {
          if (active) showError(error);
        });
    }, 350);
    return () => {
      active = false;
      clearTimeout(timer);
    };
  });

  function refreshMarkers(target: EditorView, diagnostics: typeof build.diagnostics) {
    target.dispatch({ effects: setCompileMarkers.of(markersFor(target.state.doc, diagnostics)) });
  }

  $effect(() => {
    const target = view;
    const data = projectIndex(buffer.project)?.data;
    const doc = buffer.indexText;
    if (!target || !/\.(tex|ltx)$/i.test(buffer.path)) return;
    if (!data) {
      untrack(() => target.dispatch({ effects: setUnresolvedRefs.of([]) }));
      return;
    }
    const labels = new Set(data.labels.map((item) => item.value));
    const duplicates = findDuplicateLabels(data.labels);
    const citations = new Set(data.bibliography.map((item) => item.key));
    const timer = setTimeout(() => {
      if (target.state.doc !== doc) return;
      target.dispatch({
        effects: setUnresolvedRefs.of(
          findUnresolvedRefs(doc.toString(), labels, citations, duplicates),
        ),
      });
    }, 200);
    return () => clearTimeout(timer);
  });

  $effect(() => {
    const target = view;
    const requested = buffer.jumpLine;
    if (!target || requested === null) return;
    buffer.jumpLine = null;
    untrack(() => {
      const line = target.state.doc.line(Math.min(target.state.doc.lines, Math.max(1, requested)));
      const unfold: { from: number; to: number }[] = [];
      foldedRanges(target.state).between(line.from, line.to, (from, to) => {
        unfold.push({ from, to });
      });
      target.dispatch({
        selection: { anchor: line.from },
        effects: [
          ...unfold.map((range) => unfoldEffect.of(range)),
          EditorView.scrollIntoView(line.from, { y: "center" }),
        ],
      });
      target.focus();
    });
  });

  export function search(): void {
    if (view) openSearchPanel(view);
  }

  export function foldAllSections(): void {
    if (view) foldAll(view);
  }

  export function unfoldAllSections(): void {
    if (view) unfoldAll(view);
  }

  export function sortLines(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = sortSelectedLines(view.state);
    if (spec) view.dispatch(spec);
  }

  export function trimWhitespace(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = trimTrailingWhitespace(view.state);
    if (spec) view.dispatch(spec);
  }

  export function insertDate(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = insertTodayDate(view.state);
    if (spec) view.dispatch(spec);
  }

  export function wrapEnvironment(env: string): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = wrapInEnvironment(view.state, env);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function toggleStar(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = toggleStarAtCursor(view.state);
    if (spec) view.dispatch(spec);
  }

  export function toggleMath(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = toggleMathStyle(view.state);
    if (spec) view.dispatch(spec);
  }

  export function jumpMatchingEnv(): void {
    if (!view) return;
    const spec = jumpToMatchingEnv(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function selectEnvironment(): void {
    if (!view) return;
    const spec = selectEnclosingEnv(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function convertQuotes(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = convertToLatexQuotes(view.state);
    if (spec) view.dispatch(spec);
  }

  export function titleCase(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = titleCaseSelection(view.state);
    if (spec) view.dispatch(spec);
  }

  export function alignTable(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = alignLatexTable(view.state);
    if (spec) view.dispatch(spec);
  }

  export function formatBibtex(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = formatAndSortBibtex(view.state);
    if (spec) view.dispatch(spec);
  }

  export function insertLabel(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = insertSmartLabel(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function unwrapEnvironment(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = unwrapEnclosingEnv(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function promoteSection(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = shiftSectionLevel(view.state, -1);
    if (spec) view.dispatch(spec);
  }

  export function demoteSection(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = shiftSectionLevel(view.state, 1);
    if (spec) view.dispatch(spec);
  }

  export function toggleLatexList(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = convertOrToggleLatexList(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function convertMarkdown(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = convertMarkdownToLatex(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function copyPlainText(): void {
    if (!view) return;
    const sel = view.state.selection.main;
    const source = sel.empty ? view.state.doc.toString() : view.state.sliceDoc(sel.from, sel.to);
    const plain = stripLatexToPlainText(source);
    if (!plain) return;
    void navigator.clipboard
      ?.writeText(plain)
      .then(() => {
        const words = plain.split(/\s+/).filter(Boolean).length;
        showNotice(t("editor.copiedPlainText", { count: words }));
      })
      .catch((error: unknown) => showError(error));
  }

  export function reflowParagraph(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = reflowLatexParagraph(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function stripComments(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = stripLatexComments(view.state);
    if (spec) view.dispatch(spec);
  }

  export function insertTableColumn(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = insertLatexTableColumn(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function deleteTableColumn(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = deleteLatexTableColumn(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function cycleDelimiters(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = cycleLatexDelimiters(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function convertCsvToTable(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = convertCsvToLatexTable(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export async function extractToInput(): Promise<void> {
    if (!view || buffer.readOnly || buffer.locked) return;
    const sel = view.state.selection.main;
    if (sel.empty) {
      showNotice(t("editor.extractSelectFirst"));
      return;
    }
    const selected = view.state.sliceDoc(sel.from, sel.to);
    const suggested = suggestExtractPath(selected, buffer.path);
    const answer = await promptText(t("editor.extractTitle"), t("editor.extractAction"), suggested);
    if (!answer) return;
    const target = normalizeExtractPath(answer);
    if (!target) {
      showNotice(t("editor.extractInvalidPath"));
      return;
    }
    try {
      await createFile(buffer.project, target.relPath);
      const created = await readFile(buffer.project, target.relPath);
      const body = selected.endsWith("\n") ? selected : `${selected}\n`;
      await writeFile(buffer.project, target.relPath, body, created.revision);
      const insert = `\\input{${target.inputArg}}`;
      view.dispatch({
        changes: { from: sel.from, to: sel.to, insert },
        selection: { anchor: sel.from + insert.length },
        scrollIntoView: true,
        userEvent: "input",
      });
      view.focus();
      await reloadTree();
      showNotice(t("editor.extractedToFile", { path: target.relPath }));
    } catch (error) {
      showError(error);
    }
  }

  export async function renameLabel(): Promise<void> {
    if (!view || buffer.readOnly || buffer.locked) return;
    const oldKey = findLabelKeyAt(view.state.doc.toString(), view.state.selection.main.head);
    if (!oldKey) {
      showNotice(t("editor.renameLabelNotFound"));
      return;
    }
    const answer = await promptText(
      t("editor.renameLabelTitle"),
      t("editor.renameLabelAction"),
      oldKey,
    );
    if (!answer) return;
    const result = renameLatexLabelInState(view.state, oldKey, answer);
    if (!result) return;
    view.dispatch(result.spec);
    view.focus();
    showNotice(
      t("editor.renamedLabel", {
        oldKey,
        newKey: answer.trim(),
        count: result.count,
      }),
    );
  }

  export function duplicateTableRow(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = duplicateLatexTableRow(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function transposeTable(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = transposeLatexTable(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function cycleMathEnv(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = cycleMathEnvironment(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function escapeLatex(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = escapeLatexSelection(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function sortPackages(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = sortUsepackagePreamble(view.state);
    if (spec) view.dispatch(spec);
  }

  export function sortCiteKeys(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = sortCitationKeys(view.state);
    if (spec) view.dispatch(spec);
  }

  export function deduplicateBibtex(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const res = deduplicateBibtexEntries(view.state);
    if (!res) {
      showNotice(t("editor.noDuplicateBibtex"));
      return;
    }
    view.dispatch(res.spec);
    showNotice(t("editor.deduplicatedBibtex", { count: res.removed }));
  }

  export function joinLines(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = joinSelectedLines(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function duplicateLine(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = duplicateLineOrSelection(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function insertTodo(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = insertTodoComment(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function nextTodo(): void {
    if (!view) return;
    const hit = jumpNextTodo(view.state);
    if (!hit) {
      showNotice(t("editor.noTodoFound"));
      return;
    }
    view.dispatch(hit.spec);
    view.focus();
    showNotice(t("editor.todoCounter", { index: hit.index, total: hit.total }));
  }

  export function slashToFrac(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = convertSlashToFrac(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function toUppercase(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = transformLatexCase(view.state, "upper");
    if (spec) view.dispatch(spec);
  }

  export function toLowercase(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = transformLatexCase(view.state, "lower");
    if (spec) view.dispatch(spec);
  }

  export function deduplicateLines(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = deduplicateSelectedLines(view.state);
    if (spec) view.dispatch(spec);
  }

  export function collapseBlanks(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = collapseBlankLines(view.state);
    if (spec) view.dispatch(spec);
  }

  export function unwrapCommand(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = unwrapLatexCommand(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function cycleMatrixEnv(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = cycleMatrixEnvironment(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function toggleInlineMath(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = toggleInlineMathDelimiters(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function toLatexAccents(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = unicodeToLatexAccents(view.state);
    if (spec) view.dispatch(spec);
  }

  export function toUnicodeAccents(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = latexAccentsToUnicode(view.state);
    if (spec) view.dispatch(spec);
  }

  export function nextSection(): void {
    if (!view) return;
    const hit = jumpLatexSection(view.state, 1);
    if (!hit) {
      showNotice(t("editor.noSectionFound"));
      return;
    }
    view.dispatch(hit.spec);
    view.focus();
    showNotice(
      t("editor.sectionCounter", { index: hit.index, total: hit.total, title: hit.title }),
    );
  }

  export function prevSection(): void {
    if (!view) return;
    const hit = jumpLatexSection(view.state, -1);
    if (!hit) {
      showNotice(t("editor.noSectionFound"));
      return;
    }
    view.dispatch(hit.spec);
    view.focus();
    showNotice(
      t("editor.sectionCounter", { index: hit.index, total: hit.total, title: hit.title }),
    );
  }

  export function sentencePerLine(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = oneSentencePerLine(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function normalizeWhitespace(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = normalizeLatexWhitespace(view.state);
    if (spec) view.dispatch(spec);
  }

  export function cycleCite(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = cycleCiteCommand(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function cycleRef(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = cycleRefCommand(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function swapSubSuper(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = swapSubSuperscript(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function insertFootnote(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = insertLatexFootnote(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function wrapMathText(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = wrapOrCycleMathText(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function fixMathFunctions(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = slashMathFunctions(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function sortTableByColumn(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = sortLatexTableByColumn(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function reverseLines(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = reverseSelectedLines(view.state);
    if (spec) view.dispatch(spec);
  }

  export function insertNbsp(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = addNonBreakingSpaces(view.state);
    if (spec) view.dispatch(spec);
  }

  export function smartDashes(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = convertTypographicDashes(view.state);
    if (spec) view.dispatch(spec);
  }

  export function cycleFontMath(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = cycleMathFont(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function cycleMultiply(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = cycleMathMultiply(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function copyTableCsv(): void {
    if (!view) return;
    const exported = latexTableToCsv(view.state);
    if (!exported) {
      showNotice(t("editor.noTableFound"));
      return;
    }
    void navigator.clipboard
      ?.writeText(exported.csv)
      .then(() => {
        showNotice(t("editor.copiedTableCsv", { count: exported.rows }));
      })
      .catch((error: unknown) => showError(error));
  }

  export function upgradeBooktabs(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = upgradeTableToBooktabs(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function linkifyUrl(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = linkifyUrlToLatex(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function cycleStyleText(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = cycleTextStyle(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function cycleRelation(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = cycleMathRelation(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function toggleMathDisplayStyle(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = toggleDisplayStyle(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function cleanBibtexFields(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const res = stripNoisyBibtexFields(view.state);
    if (!res) {
      showNotice(t("editor.noNoisyBibtexFields"));
      return;
    }
    view.dispatch(res.spec);
    showNotice(t("editor.cleanedBibtexFields", { count: res.removed }));
  }

  export function normalizeDois(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const res = normalizeBibtexDoi(view.state);
    if (!res) {
      showNotice(t("editor.noDoisToNormalize"));
      return;
    }
    view.dispatch(res.spec);
    showNotice(t("editor.normalizedDois", { count: res.updated }));
  }

  export function toggleItem(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = toggleItemPrefix(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function copyOutline(): void {
    if (!view) return;
    const outline = extractDocumentOutlineMarkdown(view.state);
    if (!outline) {
      showNotice(t("editor.noSectionFound"));
      return;
    }
    void navigator.clipboard
      ?.writeText(outline.markdown)
      .then(() => {
        showNotice(t("editor.copiedOutline", { count: outline.count }));
      })
      .catch((error: unknown) => showError(error));
  }

  export function cycleAccentMath(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = cycleMathAccent(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function cycleBigOp(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = cycleBigOperator(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function protectAcronyms(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const res = protectBibtexAcronyms(view.state);
    if (!res) {
      showNotice(t("editor.noBibtexAcronyms"));
      return;
    }
    view.dispatch(res.spec);
    showNotice(t("editor.protectedBibtexAcronyms", { count: res.updated }));
  }

  export function normalizePages(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const res = normalizeBibtexPages(view.state);
    if (!res) {
      showNotice(t("editor.noBibtexPages"));
      return;
    }
    view.dispatch(res.spec);
    showNotice(t("editor.normalizedBibtexPages", { count: res.updated }));
  }

  export function copyTableMarkdown(): void {
    if (!view) return;
    const exported = latexTableToMarkdown(view.state);
    if (!exported) {
      showNotice(t("editor.noTableFound"));
      return;
    }
    void navigator.clipboard
      ?.writeText(exported.markdown)
      .then(() => {
        showNotice(t("editor.copiedTableMarkdown", { count: exported.rows }));
      })
      .catch((error: unknown) => showError(error));
  }

  export function cycleColumnAlign(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = cycleTableColumnAlignment(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function cycleFloat(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = cycleFloatPlacement(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function deduplicatePackages(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const res = deduplicateUsepackages(view.state);
    if (!res) {
      showNotice(t("editor.noDuplicatePackages"));
      return;
    }
    view.dispatch(res.spec);
    showNotice(t("editor.deduplicatedPackages", { count: res.removed }));
  }

  export function cycleDots(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = cycleLatexDots(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function toggleDisplayMath(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = toggleDisplayMathDelimiters(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function moveTableColLeft(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = moveLatexTableColumn(view.state, -1);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function moveTableColRight(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = moveLatexTableColumn(view.state, 1);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function insertCases(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = insertCasesEnvironment(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function sortListItems(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = sortLatexListItems(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function cycleSetOp(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = cycleSetOperator(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function toggleMathSqrt(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = toggleSqrt(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function moveTableRowUp(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = moveLatexTableRow(view.state, -1);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function moveTableRowDown(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = moveLatexTableRow(view.state, 1);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function cycleTheoremEnv(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = cycleTheoremEnvironment(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function copyCiteKeys(): void {
    if (!view) return;
    const res = extractUniqueCiteKeys(view.state);
    if (!res) {
      showNotice(t("editor.noCiteKeysFound"));
      return;
    }
    void navigator.clipboard
      ?.writeText(res.text)
      .then(() => {
        showNotice(t("editor.copiedCiteKeys", { count: res.keys.length }));
      })
      .catch((error: unknown) => showError(error));
  }

  export function cycleSpaceMath(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = cycleMathSpace(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function toggleGreek(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = toggleGreekCase(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function boldTableHeader(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = toggleTableHeaderBold(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function insertTableMidrule(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = insertTableRuleBelow(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function copyAllLabels(): void {
    if (!view) return;
    const res = extractUniqueLabels(view.state);
    if (!res) {
      showNotice(t("editor.noLabelsFound"));
      return;
    }
    void navigator.clipboard
      ?.writeText(res.text)
      .then(() => {
        showNotice(t("editor.copiedLabels", { count: res.labels.length }));
      })
      .catch((error: unknown) => showError(error));
  }

  export function toggleCentering(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = toggleFloatCentering(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function toggleLimitsMath(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = toggleMathLimits(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function cycleFrac(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = cycleFracCommand(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function clearTableCell(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = clearLatexTableCell(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function insertEmptyTableRow(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = insertEmptyLatexTableRow(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function normalizeMonths(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const res = normalizeBibtexMonths(view.state);
    if (!res) {
      showNotice(t("editor.noBibtexMonths"));
      return;
    }
    view.dispatch(res.spec);
    showNotice(t("editor.normalizedBibtexMonths", { count: res.updated }));
  }

  export function cycleListEnv(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = cycleListEnvironment(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function cycleBinom(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = cycleBinomCommand(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function cycleBraceAnnot(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = cycleBraceAnnotation(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function deleteTableRow(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = deleteLatexTableRow(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function toggleRowBreak(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = toggleTableRowBreak(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }

  export function stripBibUrlsWithDoi(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const res = stripBibtexUrlWhenDoi(view.state);
    if (!res) {
      showNotice(t("editor.noBibtexRedundantUrls"));
      return;
    }
    view.dispatch(res.spec);
    showNotice(t("editor.strippedBibtexUrls", { count: res.removed }));
  }

  export function toggleCommentEnv(): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const spec = toggleCommentEnvironment(view.state);
    if (spec) {
      view.dispatch(spec);
      view.focus();
    }
  }
  export function format(action: FormatAction): void {
    if (view && !buffer.readOnly) applyFormat(view, action);
  }

  /** Inserts the template built from the selected text and the text before it. */
  export function insert(
    template: (selected: string, before: string) => string,
    packageName?: string,
  ): void {
    if (!view || buffer.readOnly || buffer.locked) return;
    const { from, to } = view.state.selection.main;
    const text = template(view.state.sliceDoc(from, to), view.state.sliceDoc(0, from));
    insertSnippet(view, text, packageName);
  }
</script>

<div class="host" bind:this={host}>
  {#if dragging}
    <div class="drop-overlay" aria-hidden="true">
      <span>{t("editor.dropFigure")}</span>
    </div>
  {/if}
</div>

<style>
  :global(.cm-figure-preview) {
    display: block;
    padding: 4px;
    background: #fff;
  }

  :global(.cm-math-hover) {
    max-width: 460px;
    padding: 8px 12px;
    overflow-x: auto;
    color: var(--text);
    font-size: 14px;
  }

  :global(.cm-cite-hover) {
    display: flex;
    flex-direction: column;
    gap: 3px;
    max-width: 380px;
    padding: 8px 11px;
    color: var(--text);
    font-size: 12px;
    line-height: 1.4;
  }

  :global(.cm-cite-hover-title) {
    font-weight: 600;
  }

  :global(.cm-cite-hover-meta) {
    color: var(--text-muted);
  }

  :global(.cm-cite-hover-key) {
    font-family: var(--mono);
    font-size: 11px;
    color: var(--accent);
  }

  :global(.cm-ref-hover) {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 10px;
    font-size: 12px;
    line-height: 1.4;
  }

  :global(.cm-ref-hover-key) {
    font-family: var(--mono);
    font-size: 11px;
    color: var(--text-muted);
  }

  :global(.cm-ref-hover-link) {
    border: 0;
    background: transparent;
    padding: 0;
    font-family: var(--mono);
    font-size: 11px;
    color: var(--accent);
    cursor: pointer;
    text-decoration: underline;
    text-underline-offset: 2px;
  }

  :global(.cm-ref-hover-link:hover) {
    opacity: 0.85;
  }

  :global(.cm-misspelling) {
    text-decoration: underline wavy var(--error);
    text-underline-offset: 3px;
  }

  :global(.cm-unresolved-ref) {
    text-decoration: underline dashed var(--warning);
    text-underline-offset: 3px;
  }

  :global(.cm-spelling-actions) {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    padding: 5px;
  }
  :global(.cm-spelling-actions button) {
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    background: var(--editor);
    color: var(--text);
    padding: 4px 7px;
    font: inherit;
    cursor: pointer;
  }
  :global(.cm-spelling-actions button:hover) {
    background: var(--accent-soft);
  }
  :global(.cm-compile-gutter .compile-marker) {
    display: inline-block;
    min-width: 13px;
    text-align: center;
    font-weight: 700;
    color: var(--accent);
  }

  :global(.cm-compile-gutter .compile-marker.error) {
    color: var(--error);
  }

  :global(.cm-compile-gutter .compile-marker.warning) {
    color: var(--warning);
  }

  :global(.cm-collab-caret) {
    position: relative;
    border-left: 2px solid var(--accent);
    margin-left: -1px;
    pointer-events: none;
  }

  :global(.cm-collab-label) {
    position: absolute;
    top: -1.35em;
    left: -1px;
    padding: 0 4px;
    border-radius: 3px;
    color: #fff;
    font-family: var(--font);
    font-size: 10px;
    line-height: 1.4;
    white-space: nowrap;
  }

  .host {
    position: relative;
    height: 100%;
    min-width: 0;
    min-height: 0;
  }

  .drop-overlay {
    position: absolute;
    inset: 8px;
    z-index: 10;
    display: grid;
    place-items: center;
    border: 2px dashed var(--accent);
    border-radius: var(--radius-md);
    background: color-mix(in srgb, var(--accent-soft) 85%, var(--editor));
    color: var(--text);
    font-weight: 600;
    pointer-events: none;
    backdrop-filter: blur(2px);
  }
</style>
