<script lang="ts">
  import { untrack } from "svelte";
  import { save } from "@tauri-apps/plugin-dialog";
  import { commands } from "../commands/registry";
  import { t } from "../i18n/index.svelte";
  import { synctexForward, synctexInverse } from "../ipc/compile";
  import { exportProjectPdf, exportProjectZip } from "../ipc/projects";
  import {
    layout,
    loadLayout,
    saveLayout,
    setSidebar,
    setSplit,
    setZoom,
  } from "../state/layout.svelte";
  import {
    build,
    downloadCount,
    recompile,
    saveCompileSettings,
    scheduleCompile,
    startCompile,
    stopCompile,
  } from "../state/compile.svelte";
  import { buffers, editor, openSource } from "../state/editor.svelte";
  import { showError } from "../state/feedback.svelte";
  import {
    clearProjectIndex,
    projectIndex,
    projectIndexFiles,
    refreshProjectIndex,
  } from "../state/index.svelte";
  import { closePdf, loadPdf, pdf } from "../state/pdf.svelte";
  import { collab, startCollab } from "../state/collab.svelte";
  import { closeProject, session } from "../state/session.svelte";
  import { startSpelling } from "../state/spelling.svelte";
  import LogPanel from "../compile/LogPanel.svelte";
  import CompileSettings from "../compile/CompileSettings.svelte";
  import PdfViewer from "../pdf/PdfViewer.svelte";
  import AppMenu from "../ui/AppMenu.svelte";
  import Badge from "../ui/Badge.svelte";
  import BrandMark from "../ui/BrandMark.svelte";
  import Button from "../ui/Button.svelte";
  import CommandPalette from "../ui/CommandPalette.svelte";
  import DocsQaDialog from "../ui/DocsQaDialog.svelte";
  import GoToLineDialog from "../ui/GoToLineDialog.svelte";
  import IconButton from "../ui/IconButton.svelte";
  import IdentityPromptDialog from "../ui/IdentityPromptDialog.svelte";
  import OutlineJumpDialog from "../ui/OutlineJumpDialog.svelte";
  import QuickOpenDialog from "../ui/QuickOpenDialog.svelte";
  import ShareDialog from "../ui/ShareDialog.svelte";
  import Splitter from "../ui/Splitter.svelte";
  import WrapEnvironmentDialog from "../ui/WrapEnvironmentDialog.svelte";
  import EditorPane from "../editor/EditorPane.svelte";
  import CommentsPanel from "./CommentsPanel.svelte";
  import FileTree from "./FileTree.svelte";
  import HistoryPanel from "./HistoryPanel.svelte";
  import LibraryPanel from "./LibraryPanel.svelte";
  import ProjectOutline from "./ProjectOutline.svelte";
  import ProjectSearch from "./ProjectSearch.svelte";

  // Rendered only while a project is open, so the snapshot is always there.
  const project = $derived(session.project!);
  const projectId = $derived(project.id);
  const indexFiles = $derived(projectIndexFiles(project));

  let body: HTMLElement;
  let work: HTMLElement;
  let viewer = $state<PdfViewer>();
  let editorPane = $state<EditorPane>();
  let search = $state<ProjectSearch>();
  let sidebar = $state<"files" | "search" | "history" | "comments" | "library">("files");
  let paletteOpen = $state(false);
  let quickOpen = $state(false);
  let outlineJumpOpen = $state(false);
  let goToLineOpen = $state(false);
  let wrapEnvOpen = $state(false);
  let qaOpen = $state(false);
  let shareOpen = $state(false);
  let identityOpen = $state(false);
  let focusMode = $state(false);
  let diagIndex = -1;

  function jumpDiagnostic(delta: number): void {
    const errorsWithFile = build.diagnostics.filter(
      (d) => d.file !== null && d.severity === "error",
    );
    const list = errorsWithFile.length
      ? errorsWithFile
      : build.diagnostics.filter((d) => d.file !== null);
    if (!list.length) return;
    diagIndex =
      diagIndex < 0
        ? delta > 0
          ? 0
          : list.length - 1
        : (diagIndex + delta + list.length) % list.length;
    const item = list[diagIndex];
    if (item?.file) void openSource(item.file, item.line);
  }
  let jumpRequest = 0;
  let previousEdits = untrack(() => editor.contentChanges);
  let logChoice = $state<boolean | null>(null);
  const logsOpen = $derived(logChoice ?? build.state === "failed");
  const errors = $derived(build.diagnostics.filter(({ severity }) => severity === "error").length);

  $effect(() => loadLayout(projectId));
  $effect(() => saveLayout(projectId));
  $effect(() => startCompile(projectId));
  $effect(() => startCollab(projectId));
  $effect(() => {
    const id = projectId;
    return untrack(() => startSpelling(id));
  });
  $effect(() => saveCompileSettings(projectId));
  $effect(() => {
    const edits = editor.contentChanges;
    const id = projectId;
    if (edits !== previousEdits) untrack(() => scheduleCompile(id));
    previousEdits = edits;
  });
  $effect(() => {
    const id = projectId;
    return () => clearProjectIndex(id);
  });
  $effect(() => refreshProjectIndex(projectId, indexFiles, buffers.values()));
  $effect(() => {
    void projectId;
    return closePdf;
  });
  $effect(() => {
    if (build.published !== null) void loadPdf(projectId, build.published);
  });

  $effect(() => {
    if (build.state === "running") logChoice = null;
  });

  const running = $derived(build.state === "running");
  const downloads = $derived(running ? downloadCount(build.rawLog) : 0);
  const runningText = $derived(
    downloads ? t("compile.downloading", { count: downloads }) : t("compile.running"),
  );
  const finished = $derived(
    build.state === "idle" || build.state === "running" ? null : build.state,
  );
  const seconds = $derived(
    build.elapsedMs === null ? "" : `${(build.elapsedMs / 1000).toFixed(1)} s`,
  );

  function stillCurrent(id: string, compile: number, request: number): boolean {
    return (
      session.project?.id === id && pdf.current?.compile === compile && request === jumpRequest
    );
  }

  async function goToPdf(): Promise<void> {
    const id = projectId;
    const compile = pdf.current?.compile;
    const file = editor.active;
    const state = file && buffers.get(file)?.state;
    if (compile === undefined || !file || !state) return;
    const request = ++jumpRequest;
    const line = state.doc.lineAt(state.selection.main.head).number;
    try {
      const areas = await synctexForward(id, compile, file, line);
      if (!stillCurrent(id, compile, request) || editor.active !== file) return;
      if (!areas.length) {
        showError({ message_key: "sync.noMatch" });
        return;
      }
      logChoice = false;
      viewer?.jumpTo(areas, compile);
    } catch (error) {
      if (stillCurrent(id, compile, request)) showError(error);
    }
  }

  async function goToSource(page: number, x: number, y: number): Promise<void> {
    const id = projectId;
    const compile = pdf.current?.compile;
    if (compile === undefined) return;
    const request = ++jumpRequest;
    try {
      const source = await synctexInverse(id, compile, page, x, y);
      if (!stillCurrent(id, compile, request)) return;
      if (source) await openSource(source.file, source.line);
      else showError({ message_key: "sync.noMatch" });
    } catch (error) {
      if (stillCurrent(id, compile, request)) showError(error);
    }
  }

  $effect(() => {
    const cleanups = [
      commands.register({
        id: "palette.open",
        titleKey: "palette.title",
        defaultKeys: "Mod+Shift+P",
        run: () => {
          paletteOpen = true;
        },
      }),
      commands.register({
        id: "help.askGuides",
        titleKey: "qa.title",
        defaultKeys: "",
        run: () => {
          qaOpen = true;
        },
      }),
      commands.register({
        id: "compile.saveAndRun",
        titleKey: "palette.saveAndCompile",
        defaultKeys: "Mod+S",
        run: () => recompile(),
      }),
      commands.register({
        id: "compile.run",
        titleKey: "compile.run",
        defaultKeys: "Mod+Enter",
        run: () => recompile(),
      }),
      commands.register({
        id: "compile.stop",
        titleKey: "compile.stop",
        defaultKeys: null,
        when: () => running,
        run: () => stopCompile(),
      }),
      commands.register({
        id: "compile.logs",
        titleKey: "compile.logs",
        defaultKeys: "Mod+Shift+L",
        run: () => {
          logChoice = !logsOpen;
        },
      }),
      commands.register({
        id: "sync.toPdf",
        titleKey: "sync.toPdf",
        defaultKeys: "Mod+Alt+J",
        when: () => Boolean(pdf.current && editor.active),
        run: () => goToPdf(),
      }),
      commands.register({
        id: "sync.toSource",
        titleKey: "sync.toSource",
        defaultKeys: null,
        when: () => Boolean(pdf.current),
        run: () => {
          viewer?.sourceAtCenter();
        },
      }),
      commands.register({
        id: "sidebar.files",
        titleKey: "tree.title",
        defaultKeys: "Mod+Shift+E",
        run: () => {
          sidebar = "files";
        },
      }),
      commands.register({
        id: "sidebar.search",
        titleKey: "projectSearch.title",
        defaultKeys: "Mod+Shift+F",
        run: () => {
          sidebar = "search";
          search?.focus();
        },
      }),
      commands.register({
        id: "sidebar.history",
        titleKey: "history.title",
        defaultKeys: "Mod+Shift+H",
        run: () => {
          sidebar = sidebar === "history" ? "files" : "history";
        },
      }),
      commands.register({
        id: "sidebar.comments",
        titleKey: "comments.title",
        defaultKeys: "Mod+Shift+M",
        run: () => {
          sidebar = sidebar === "comments" ? "files" : "comments";
        },
      }),
      commands.register({
        id: "project.home",
        titleKey: "topbar.home",
        defaultKeys: null,
        run: () => closeProject(),
      }),
      commands.register({
        id: "view.focusMode",
        titleKey: "topbar.focusMode",
        defaultKeys: "Mod+\\",
        run: () => {
          focusMode = !focusMode;
        },
      }),
      commands.register({
        id: "file.quickOpen",
        titleKey: "quickOpen.title",
        defaultKeys: "Mod+P",
        run: () => {
          quickOpen = true;
        },
      }),
      commands.register({
        id: "outline.jump",
        titleKey: "outlineJump.title",
        defaultKeys: "Mod+Shift+O",
        run: () => {
          outlineJumpOpen = true;
        },
      }),
      commands.register({
        id: "editor.goToLine",
        titleKey: "goToLine.title",
        defaultKeys: "Mod+G",
        run: () => {
          if (editor.active) goToLineOpen = true;
        },
      }),
      commands.register({
        id: "editor.foldAll",
        titleKey: "editor.foldAll",
        defaultKeys: null,
        run: () => editorPane?.foldAll(),
      }),
      commands.register({
        id: "editor.unfoldAll",
        titleKey: "editor.unfoldAll",
        defaultKeys: null,
        run: () => editorPane?.unfoldAll(),
      }),
      commands.register({
        id: "editor.sortLines",
        titleKey: "editor.sortLines",
        defaultKeys: null,
        run: () => editorPane?.sortLines(),
      }),
      commands.register({
        id: "editor.trimWhitespace",
        titleKey: "editor.trimWhitespace",
        defaultKeys: null,
        run: () => editorPane?.trimWhitespace(),
      }),
      commands.register({
        id: "editor.insertDate",
        titleKey: "editor.insertDate",
        defaultKeys: null,
        run: () => editorPane?.insertDate(),
      }),
      commands.register({
        id: "editor.wrapEnvironment",
        titleKey: "wrapEnv.title",
        defaultKeys: "Mod+Shift+E",
        run: () => {
          if (editor.active) wrapEnvOpen = true;
        },
      }),
      commands.register({
        id: "editor.toggleStar",
        titleKey: "editor.toggleStar",
        defaultKeys: null,
        run: () => editorPane?.toggleStar(),
      }),
      commands.register({
        id: "editor.toggleMathStyle",
        titleKey: "editor.toggleMathStyle",
        defaultKeys: null,
        run: () => editorPane?.toggleMath(),
      }),
      commands.register({
        id: "editor.jumpMatchingEnv",
        titleKey: "editor.jumpMatchingEnv",
        defaultKeys: "Mod+M",
        run: () => editorPane?.jumpMatchingEnv(),
      }),
      commands.register({
        id: "editor.selectEnvironment",
        titleKey: "editor.selectEnvironment",
        defaultKeys: null,
        run: () => editorPane?.selectEnvironment(),
      }),
      commands.register({
        id: "editor.convertQuotes",
        titleKey: "editor.convertQuotes",
        defaultKeys: null,
        run: () => editorPane?.convertQuotes(),
      }),
      commands.register({
        id: "editor.titleCase",
        titleKey: "editor.titleCase",
        defaultKeys: null,
        run: () => editorPane?.titleCase(),
      }),
      commands.register({
        id: "editor.alignTable",
        titleKey: "editor.alignTable",
        defaultKeys: null,
        run: () => editorPane?.alignTable(),
      }),
      commands.register({
        id: "editor.formatBibtex",
        titleKey: "editor.formatBibtex",
        defaultKeys: null,
        run: () => editorPane?.formatBibtex(),
      }),
      commands.register({
        id: "editor.insertSmartLabel",
        titleKey: "editor.insertSmartLabel",
        defaultKeys: null,
        run: () => editorPane?.insertLabel(),
      }),
      commands.register({
        id: "editor.unwrapEnvironment",
        titleKey: "editor.unwrapEnvironment",
        defaultKeys: null,
        run: () => editorPane?.unwrapEnvironment(),
      }),
      commands.register({
        id: "editor.promoteSection",
        titleKey: "editor.promoteSection",
        defaultKeys: null,
        run: () => editorPane?.promoteSection(),
      }),
      commands.register({
        id: "editor.demoteSection",
        titleKey: "editor.demoteSection",
        defaultKeys: null,
        run: () => editorPane?.demoteSection(),
      }),
      commands.register({
        id: "editor.toggleLatexList",
        titleKey: "editor.toggleLatexList",
        defaultKeys: null,
        run: () => editorPane?.toggleLatexList(),
      }),
      commands.register({
        id: "editor.convertMarkdown",
        titleKey: "editor.convertMarkdown",
        defaultKeys: null,
        run: () => editorPane?.convertMarkdown(),
      }),
      commands.register({
        id: "editor.copyPlainText",
        titleKey: "editor.copyPlainText",
        defaultKeys: null,
        run: () => editorPane?.copyPlainText(),
      }),
      commands.register({
        id: "editor.reflowParagraph",
        titleKey: "editor.reflowParagraph",
        defaultKeys: null,
        run: () => editorPane?.reflowParagraph(),
      }),
      commands.register({
        id: "editor.stripComments",
        titleKey: "editor.stripComments",
        defaultKeys: null,
        run: () => editorPane?.stripComments(),
      }),
      commands.register({
        id: "editor.insertTableColumn",
        titleKey: "editor.insertTableColumn",
        defaultKeys: null,
        run: () => editorPane?.insertTableColumn(),
      }),
      commands.register({
        id: "editor.deleteTableColumn",
        titleKey: "editor.deleteTableColumn",
        defaultKeys: null,
        run: () => editorPane?.deleteTableColumn(),
      }),
      commands.register({
        id: "editor.cycleDelimiters",
        titleKey: "editor.cycleDelimiters",
        defaultKeys: null,
        run: () => editorPane?.cycleDelimiters(),
      }),
      commands.register({
        id: "editor.convertCsvToTable",
        titleKey: "editor.convertCsvToTable",
        defaultKeys: null,
        run: () => editorPane?.convertCsvToTable(),
      }),
      commands.register({
        id: "editor.extractToInput",
        titleKey: "editor.extractToInput",
        defaultKeys: null,
        run: () => editorPane?.extractToInput(),
      }),
      commands.register({
        id: "editor.renameLabel",
        titleKey: "editor.renameLabel",
        defaultKeys: null,
        run: () => editorPane?.renameLabel(),
      }),
      commands.register({
        id: "editor.duplicateTableRow",
        titleKey: "editor.duplicateTableRow",
        defaultKeys: null,
        run: () => editorPane?.duplicateTableRow(),
      }),
      commands.register({
        id: "editor.transposeTable",
        titleKey: "editor.transposeTable",
        defaultKeys: null,
        run: () => editorPane?.transposeTable(),
      }),
      commands.register({
        id: "editor.cycleMathEnv",
        titleKey: "editor.cycleMathEnv",
        defaultKeys: null,
        run: () => editorPane?.cycleMathEnv(),
      }),
      commands.register({
        id: "editor.escapeLatex",
        titleKey: "editor.escapeLatex",
        defaultKeys: null,
        run: () => editorPane?.escapeLatex(),
      }),
      commands.register({
        id: "editor.sortPackages",
        titleKey: "editor.sortPackages",
        defaultKeys: null,
        run: () => editorPane?.sortPackages(),
      }),
      commands.register({
        id: "editor.sortCiteKeys",
        titleKey: "editor.sortCiteKeys",
        defaultKeys: null,
        run: () => editorPane?.sortCiteKeys(),
      }),
      commands.register({
        id: "editor.deduplicateBibtex",
        titleKey: "editor.deduplicateBibtex",
        defaultKeys: null,
        run: () => editorPane?.deduplicateBibtex(),
      }),
      commands.register({
        id: "editor.joinLines",
        titleKey: "editor.joinLines",
        defaultKeys: null,
        run: () => editorPane?.joinLines(),
      }),
      commands.register({
        id: "editor.duplicateLine",
        titleKey: "editor.duplicateLine",
        defaultKeys: null,
        run: () => editorPane?.duplicateLine(),
      }),
      commands.register({
        id: "editor.insertTodo",
        titleKey: "editor.insertTodo",
        defaultKeys: null,
        run: () => editorPane?.insertTodo(),
      }),
      commands.register({
        id: "editor.nextTodo",
        titleKey: "editor.nextTodo",
        defaultKeys: null,
        run: () => editorPane?.nextTodo(),
      }),
      commands.register({
        id: "editor.slashToFrac",
        titleKey: "editor.slashToFrac",
        defaultKeys: null,
        run: () => editorPane?.slashToFrac(),
      }),
      commands.register({
        id: "editor.toUppercase",
        titleKey: "editor.toUppercase",
        defaultKeys: null,
        run: () => editorPane?.toUppercase(),
      }),
      commands.register({
        id: "editor.toLowercase",
        titleKey: "editor.toLowercase",
        defaultKeys: null,
        run: () => editorPane?.toLowercase(),
      }),
      commands.register({
        id: "editor.deduplicateLines",
        titleKey: "editor.deduplicateLines",
        defaultKeys: null,
        run: () => editorPane?.deduplicateLines(),
      }),
      commands.register({
        id: "editor.collapseBlanks",
        titleKey: "editor.collapseBlanks",
        defaultKeys: null,
        run: () => editorPane?.collapseBlanks(),
      }),
      commands.register({
        id: "editor.unwrapCommand",
        titleKey: "editor.unwrapCommand",
        defaultKeys: null,
        run: () => editorPane?.unwrapCommand(),
      }),
      commands.register({
        id: "editor.cycleMatrixEnv",
        titleKey: "editor.cycleMatrixEnv",
        defaultKeys: null,
        run: () => editorPane?.cycleMatrixEnv(),
      }),
      commands.register({
        id: "editor.toggleInlineMath",
        titleKey: "editor.toggleInlineMath",
        defaultKeys: null,
        run: () => editorPane?.toggleInlineMath(),
      }),
      commands.register({
        id: "editor.toLatexAccents",
        titleKey: "editor.toLatexAccents",
        defaultKeys: null,
        run: () => editorPane?.toLatexAccents(),
      }),
      commands.register({
        id: "editor.toUnicodeAccents",
        titleKey: "editor.toUnicodeAccents",
        defaultKeys: null,
        run: () => editorPane?.toUnicodeAccents(),
      }),
      commands.register({
        id: "editor.nextSection",
        titleKey: "editor.nextSection",
        defaultKeys: null,
        run: () => editorPane?.nextSection(),
      }),
      commands.register({
        id: "editor.prevSection",
        titleKey: "editor.prevSection",
        defaultKeys: null,
        run: () => editorPane?.prevSection(),
      }),
      commands.register({
        id: "editor.sentencePerLine",
        titleKey: "editor.sentencePerLine",
        defaultKeys: null,
        run: () => editorPane?.sentencePerLine(),
      }),
      commands.register({
        id: "editor.normalizeWhitespace",
        titleKey: "editor.normalizeWhitespace",
        defaultKeys: null,
        run: () => editorPane?.normalizeWhitespace(),
      }),
      commands.register({
        id: "editor.cycleCite",
        titleKey: "editor.cycleCite",
        defaultKeys: null,
        run: () => editorPane?.cycleCite(),
      }),
      commands.register({
        id: "editor.cycleRef",
        titleKey: "editor.cycleRef",
        defaultKeys: null,
        run: () => editorPane?.cycleRef(),
      }),
      commands.register({
        id: "editor.swapSubSuper",
        titleKey: "editor.swapSubSuper",
        defaultKeys: null,
        run: () => editorPane?.swapSubSuper(),
      }),
      commands.register({
        id: "editor.insertFootnote",
        titleKey: "editor.insertFootnote",
        defaultKeys: null,
        run: () => editorPane?.insertFootnote(),
      }),
      commands.register({
        id: "editor.wrapMathText",
        titleKey: "editor.wrapMathText",
        defaultKeys: null,
        run: () => editorPane?.wrapMathText(),
      }),
      commands.register({
        id: "editor.fixMathFunctions",
        titleKey: "editor.fixMathFunctions",
        defaultKeys: null,
        run: () => editorPane?.fixMathFunctions(),
      }),
      commands.register({
        id: "editor.sortTableByColumn",
        titleKey: "editor.sortTableByColumn",
        defaultKeys: null,
        run: () => editorPane?.sortTableByColumn(),
      }),
      commands.register({
        id: "editor.reverseLines",
        titleKey: "editor.reverseLines",
        defaultKeys: null,
        run: () => editorPane?.reverseLines(),
      }),
      commands.register({
        id: "editor.insertNbsp",
        titleKey: "editor.insertNbsp",
        defaultKeys: null,
        run: () => editorPane?.insertNbsp(),
      }),
      commands.register({
        id: "editor.smartDashes",
        titleKey: "editor.smartDashes",
        defaultKeys: null,
        run: () => editorPane?.smartDashes(),
      }),
      commands.register({
        id: "editor.cycleFontMath",
        titleKey: "editor.cycleFontMath",
        defaultKeys: null,
        run: () => editorPane?.cycleFontMath(),
      }),
      commands.register({
        id: "editor.cycleMultiply",
        titleKey: "editor.cycleMultiply",
        defaultKeys: null,
        run: () => editorPane?.cycleMultiply(),
      }),
      commands.register({
        id: "editor.copyTableCsv",
        titleKey: "editor.copyTableCsv",
        defaultKeys: null,
        run: () => editorPane?.copyTableCsv(),
      }),
      commands.register({
        id: "editor.upgradeBooktabs",
        titleKey: "editor.upgradeBooktabs",
        defaultKeys: null,
        run: () => editorPane?.upgradeBooktabs(),
      }),
      commands.register({
        id: "editor.linkifyUrl",
        titleKey: "editor.linkifyUrl",
        defaultKeys: null,
        run: () => editorPane?.linkifyUrl(),
      }),
      commands.register({
        id: "editor.cycleStyleText",
        titleKey: "editor.cycleStyleText",
        defaultKeys: null,
        run: () => editorPane?.cycleStyleText(),
      }),
      commands.register({
        id: "editor.cycleRelation",
        titleKey: "editor.cycleRelation",
        defaultKeys: null,
        run: () => editorPane?.cycleRelation(),
      }),
      commands.register({
        id: "editor.toggleMathDisplayStyle",
        titleKey: "editor.toggleMathDisplayStyle",
        defaultKeys: null,
        run: () => editorPane?.toggleMathDisplayStyle(),
      }),
      commands.register({
        id: "editor.cleanBibtexFields",
        titleKey: "editor.cleanBibtexFields",
        defaultKeys: null,
        run: () => editorPane?.cleanBibtexFields(),
      }),
      commands.register({
        id: "editor.normalizeDois",
        titleKey: "editor.normalizeDois",
        defaultKeys: null,
        run: () => editorPane?.normalizeDois(),
      }),
      commands.register({
        id: "editor.toggleItem",
        titleKey: "editor.toggleItem",
        defaultKeys: null,
        run: () => editorPane?.toggleItem(),
      }),
      commands.register({
        id: "editor.copyOutline",
        titleKey: "editor.copyOutline",
        defaultKeys: null,
        run: () => editorPane?.copyOutline(),
      }),
      commands.register({
        id: "editor.cycleAccentMath",
        titleKey: "editor.cycleAccentMath",
        defaultKeys: null,
        run: () => editorPane?.cycleAccentMath(),
      }),
      commands.register({
        id: "editor.cycleBigOp",
        titleKey: "editor.cycleBigOp",
        defaultKeys: null,
        run: () => editorPane?.cycleBigOp(),
      }),
      commands.register({
        id: "editor.protectAcronyms",
        titleKey: "editor.protectAcronyms",
        defaultKeys: null,
        run: () => editorPane?.protectAcronyms(),
      }),
      commands.register({
        id: "editor.normalizePages",
        titleKey: "editor.normalizePages",
        defaultKeys: null,
        run: () => editorPane?.normalizePages(),
      }),
      commands.register({
        id: "editor.copyTableMarkdown",
        titleKey: "editor.copyTableMarkdown",
        defaultKeys: null,
        run: () => editorPane?.copyTableMarkdown(),
      }),
      commands.register({
        id: "editor.cycleColumnAlign",
        titleKey: "editor.cycleColumnAlign",
        defaultKeys: null,
        run: () => editorPane?.cycleColumnAlign(),
      }),
      commands.register({
        id: "editor.cycleFloat",
        titleKey: "editor.cycleFloat",
        defaultKeys: null,
        run: () => editorPane?.cycleFloat(),
      }),
      commands.register({
        id: "editor.deduplicatePackages",
        titleKey: "editor.deduplicatePackages",
        defaultKeys: null,
        run: () => editorPane?.deduplicatePackages(),
      }),
      commands.register({
        id: "editor.cycleDots",
        titleKey: "editor.cycleDots",
        defaultKeys: null,
        run: () => editorPane?.cycleDots(),
      }),
      commands.register({
        id: "editor.toggleDisplayMath",
        titleKey: "editor.toggleDisplayMath",
        defaultKeys: null,
        run: () => editorPane?.toggleDisplayMath(),
      }),
      commands.register({
        id: "editor.moveTableColLeft",
        titleKey: "editor.moveTableColLeft",
        defaultKeys: null,
        run: () => editorPane?.moveTableColLeft(),
      }),
      commands.register({
        id: "editor.moveTableColRight",
        titleKey: "editor.moveTableColRight",
        defaultKeys: null,
        run: () => editorPane?.moveTableColRight(),
      }),
      commands.register({
        id: "editor.insertCases",
        titleKey: "editor.insertCases",
        defaultKeys: null,
        run: () => editorPane?.insertCases(),
      }),
      commands.register({
        id: "editor.sortListItems",
        titleKey: "editor.sortListItems",
        defaultKeys: null,
        run: () => editorPane?.sortListItems(),
      }),
      commands.register({
        id: "editor.cycleSetOp",
        titleKey: "editor.cycleSetOp",
        defaultKeys: null,
        run: () => editorPane?.cycleSetOp(),
      }),
      commands.register({
        id: "editor.toggleMathSqrt",
        titleKey: "editor.toggleMathSqrt",
        defaultKeys: null,
        run: () => editorPane?.toggleMathSqrt(),
      }),
      commands.register({
        id: "editor.moveTableRowUp",
        titleKey: "editor.moveTableRowUp",
        defaultKeys: null,
        run: () => editorPane?.moveTableRowUp(),
      }),
      commands.register({
        id: "editor.moveTableRowDown",
        titleKey: "editor.moveTableRowDown",
        defaultKeys: null,
        run: () => editorPane?.moveTableRowDown(),
      }),
      commands.register({
        id: "editor.cycleTheoremEnv",
        titleKey: "editor.cycleTheoremEnv",
        defaultKeys: null,
        run: () => editorPane?.cycleTheoremEnv(),
      }),
      commands.register({
        id: "editor.copyCiteKeys",
        titleKey: "editor.copyCiteKeys",
        defaultKeys: null,
        run: () => editorPane?.copyCiteKeys(),
      }),
      commands.register({
        id: "editor.cycleSpaceMath",
        titleKey: "editor.cycleSpaceMath",
        defaultKeys: null,
        run: () => editorPane?.cycleSpaceMath(),
      }),
      commands.register({
        id: "editor.toggleGreek",
        titleKey: "editor.toggleGreek",
        defaultKeys: null,
        run: () => editorPane?.toggleGreek(),
      }),
      commands.register({
        id: "editor.boldTableHeader",
        titleKey: "editor.boldTableHeader",
        defaultKeys: null,
        run: () => editorPane?.boldTableHeader(),
      }),
      commands.register({
        id: "editor.insertTableMidrule",
        titleKey: "editor.insertTableMidrule",
        defaultKeys: null,
        run: () => editorPane?.insertTableMidrule(),
      }),
      commands.register({
        id: "editor.copyAllLabels",
        titleKey: "editor.copyAllLabels",
        defaultKeys: null,
        run: () => editorPane?.copyAllLabels(),
      }),
      commands.register({
        id: "editor.toggleCentering",
        titleKey: "editor.toggleCentering",
        defaultKeys: null,
        run: () => editorPane?.toggleCentering(),
      }),
      commands.register({
        id: "editor.toggleLimitsMath",
        titleKey: "editor.toggleLimitsMath",
        defaultKeys: null,
        run: () => editorPane?.toggleLimitsMath(),
      }),
      commands.register({
        id: "editor.cycleFrac",
        titleKey: "editor.cycleFrac",
        defaultKeys: null,
        run: () => editorPane?.cycleFrac(),
      }),
      commands.register({
        id: "editor.clearTableCell",
        titleKey: "editor.clearTableCell",
        defaultKeys: null,
        run: () => editorPane?.clearTableCell(),
      }),
      commands.register({
        id: "editor.insertEmptyTableRow",
        titleKey: "editor.insertEmptyTableRow",
        defaultKeys: null,
        run: () => editorPane?.insertEmptyTableRow(),
      }),
      commands.register({
        id: "editor.normalizeMonths",
        titleKey: "editor.normalizeMonths",
        defaultKeys: null,
        run: () => editorPane?.normalizeMonths(),
      }),
      commands.register({
        id: "editor.cycleListEnv",
        titleKey: "editor.cycleListEnv",
        defaultKeys: null,
        run: () => editorPane?.cycleListEnv(),
      }),
      commands.register({
        id: "editor.cycleBinom",
        titleKey: "editor.cycleBinom",
        defaultKeys: null,
        run: () => editorPane?.cycleBinom(),
      }),
      commands.register({
        id: "editor.cycleBraceAnnot",
        titleKey: "editor.cycleBraceAnnot",
        defaultKeys: null,
        run: () => editorPane?.cycleBraceAnnot(),
      }),
      commands.register({
        id: "editor.deleteTableRow",
        titleKey: "editor.deleteTableRow",
        defaultKeys: null,
        run: () => editorPane?.deleteTableRow(),
      }),
      commands.register({
        id: "editor.toggleRowBreak",
        titleKey: "editor.toggleRowBreak",
        defaultKeys: null,
        run: () => editorPane?.toggleRowBreak(),
      }),
      commands.register({
        id: "editor.stripBibUrlsWithDoi",
        titleKey: "editor.stripBibUrlsWithDoi",
        defaultKeys: null,
        run: () => editorPane?.stripBibUrlsWithDoi(),
      }),
      commands.register({
        id: "editor.toggleCommentEnv",
        titleKey: "editor.toggleCommentEnv",
        defaultKeys: null,
        run: () => editorPane?.toggleCommentEnv(),
      }),
      commands.register({
        id: "compile.nextError",
        titleKey: "compile.nextError",
        defaultKeys: "F8",
        run: () => jumpDiagnostic(1),
      }),
      commands.register({
        id: "compile.prevError",
        titleKey: "compile.prevError",
        defaultKeys: "Shift+F8",
        run: () => jumpDiagnostic(-1),
      }),
      commands.register({
        id: "compile.scratch",
        titleKey: "compile.scratch",
        defaultKeys: null,
        run: () => recompile(true),
      }),
      commands.register({
        id: "archive.downloadPdf",
        titleKey: "archive.downloadPdf",
        defaultKeys: null,
        run: async () => {
          try {
            const dest = await save({
              defaultPath: `${project.name}.pdf`,
              filters: [{ name: "PDF", extensions: ["pdf"] }],
            });
            if (dest) await exportProjectPdf(project.root, dest);
          } catch (error) {
            showError(error);
          }
        },
      }),
      commands.register({
        id: "archive.exportZip",
        titleKey: "archive.exportZip",
        defaultKeys: null,
        run: async () => {
          try {
            const dest = await save({
              defaultPath: `${project.name}.zip`,
              filters: [{ name: "ZIP", extensions: ["zip"] }],
            });
            if (dest) await exportProjectZip(project.root, dest);
          } catch (error) {
            showError(error);
          }
        },
      }),
      commands.register({
        id: "pdf.fitWidth",
        titleKey: "pdf.fitWidth",
        defaultKeys: null,
        run: () => setZoom("width"),
      }),
      commands.register({
        id: "pdf.fitPage",
        titleKey: "pdf.fitPage",
        defaultKeys: null,
        run: () => setZoom("page"),
      }),
      commands.register({
        id: "pdf.dim",
        titleKey: "pdf.dim",
        defaultKeys: null,
        run: () => {
          layout.dim = !layout.dim;
        },
      }),
      commands.register({
        id: "pdf.zoomIn",
        titleKey: "pdf.zoomIn",
        defaultKeys: null,
        run: () => viewer?.zoomIn(),
      }),
      commands.register({
        id: "pdf.zoomOut",
        titleKey: "pdf.zoomOut",
        defaultKeys: null,
        run: () => viewer?.zoomOut(),
      }),
      commands.register({
        id: "pdf.rotate",
        titleKey: "pdf.rotate",
        defaultKeys: null,
        run: () => viewer?.rotatePage(),
      }),
      commands.register({
        id: "pdf.twoPage",
        titleKey: "pdf.twoPage",
        defaultKeys: null,
        run: () => viewer?.toggleTwoPage(),
      }),
      commands.register({
        id: "pdf.search",
        titleKey: "pdf.search",
        defaultKeys: null,
        run: () => viewer?.openSearch(),
      }),
    ];
    return () => {
      for (const cleanup of cleanups) cleanup();
    };
  });

  function shortcuts(event: KeyboardEvent): void {
    if (paletteOpen || quickOpen || outlineJumpOpen || goToLineOpen || wrapEnvOpen) return;
    commands.handleKeydown(event);
  }
</script>

<svelte:window onkeydown={shortcuts} />

<div class="screen">
  <header>
    <AppMenu />
    <button
      type="button"
      class="brand-home"
      title={t("topbar.home")}
      aria-label={t("topbar.home")}
      onclick={closeProject}
    >
      <BrandMark size={18} />
    </button>
    <IconButton
      icon="sidebar"
      label={t("topbar.focusMode")}
      active={focusMode}
      onclick={() => (focusMode = !focusMode)}
    />
    <div class="title">
      <strong>{project.name}</strong>
      {#if project.main_file}<Badge>{project.main_file}</Badge>{/if}
    </div>
    {#if collab.status}
      <button
        type="button"
        class="user-pill"
        title={t("identity.rename")}
        onclick={() => (identityOpen = true)}
      >
        <span class="user-dot" style:background={collab.color}></span>
        <span>{collab.displayName || t("identity.setName")}</span>
      </button>
    {/if}
    <Button onclick={() => (shareOpen = true)}>
      {collab.status ? t("share.shared") : t("share.button")}
    </Button>
    <CompileSettings />
    {#if running}
      <span class="compiling" role="status">
        <span class="spinner" aria-hidden="true"></span>
        <span>{runningText}</span>
      </span>
    {:else if finished}
      <span class="result {build.state}">{t(`compile.${finished}`)} {seconds}</span>
    {/if}
    <button
      type="button"
      class="logs"
      aria-pressed={logsOpen}
      onclick={() => (logChoice = !logsOpen)}
    >
      {t("compile.logs")}
      {#if errors}
        <span class="error-badge" aria-label={t("compile.errorCount", { count: errors })}>
          {errors}
        </span>
      {/if}
    </button>
    {#if running}
      <Button onclick={stopCompile}>{t("compile.stop")}</Button>
    {:else}
      <Button variant="primary" onclick={() => recompile()}>{t("compile.run")}</Button>
    {/if}
  </header>
  <div
    class="body"
    class:focus={focusMode}
    bind:this={body}
    style:grid-template-columns={focusMode
      ? "minmax(0, 1fr)"
      : `44px ${layout.sidebar}px 4px minmax(0, 1fr)`}
  >
    {#if !focusMode}
      <nav>
        <IconButton
          icon="files"
          label={t("tree.title")}
          active={sidebar === "files"}
          onclick={() => (sidebar = "files")}
        />
        <IconButton
          icon="search"
          label={t("projectSearch.title")}
          active={sidebar === "search"}
          onclick={() => (sidebar = sidebar === "search" ? "files" : "search")}
        />
        <IconButton
          icon="history"
          label={t("history.title")}
          active={sidebar === "history"}
          onclick={() => (sidebar = sidebar === "history" ? "files" : "history")}
        />
        <IconButton
          icon="comment"
          label={t("comments.title")}
          active={sidebar === "comments"}
          onclick={() => (sidebar = sidebar === "comments" ? "files" : "comments")}
        />
        <IconButton
          icon="book"
          label={t("library.title")}
          active={sidebar === "library"}
          onclick={() => (sidebar = sidebar === "library" ? "files" : "library")}
        />
      </nav>
      <aside>
        <div class="sidebar" class:shown={sidebar === "files"}>
          <FileTree />
          {#key projectId}
            <ProjectOutline outline={projectIndex(projectId)?.data?.outline} />
          {/key}
        </div>
        <div class="sidebar" class:shown={sidebar === "search"}>
          {#key projectId}
            <ProjectSearch project={projectId} visible={sidebar === "search"} bind:this={search} />
          {/key}
        </div>
        <div class="sidebar" class:shown={sidebar === "history"}>
          {#key projectId}
            <HistoryPanel project={projectId} visible={sidebar === "history"} />
          {/key}
        </div>
        <div class="sidebar" class:shown={sidebar === "comments"}>
          {#key projectId}
            <CommentsPanel project={projectId} visible={sidebar === "comments"} />
          {/key}
        </div>
        <div class="sidebar" class:shown={sidebar === "library"}>
          <LibraryPanel {projectId} oncite={(key) => editorPane?.insertText(`\\cite{${key}}`)} />
        </div>
      </aside>
      <Splitter
        label={t("splitter.sidebar")}
        onmove={(x) => setSidebar(x - body.getBoundingClientRect().left - 44)}
      />
    {/if}
    <div
      class="work"
      bind:this={work}
      style:grid-template-columns="minmax(0, {layout.split}fr) 4px minmax(0, {1 - layout.split}fr)"
    >
      <EditorPane bind:this={editorPane} ongotoline={() => (goToLineOpen = true)} />
      <div class="pdf-divider">
        <Splitter
          label={t("splitter.pdf")}
          onmove={(x) => {
            const box = work.getBoundingClientRect();
            setSplit((x - box.left) / box.width);
          }}
        />
        {#if pdf.current}
          <div class="sync-actions">
            {#if editor.active}
              <IconButton icon="chevronRight" label={t("sync.toPdf")} onclick={goToPdf} />
            {/if}
            <IconButton
              icon="chevronLeft"
              label={t("sync.toSource")}
              onclick={() => viewer?.sourceAtCenter()}
            />
          </div>
        {/if}
      </div>
      <section class="pdf" class:with-logs={logsOpen && pdf.current}>
        <div
          class="preview"
          class:covered={logsOpen && !pdf.current}
          inert={logsOpen && !pdf.current}
        >
          {#if running}
            <div class="pdf-compiling" role="status">
              <span class="spinner" aria-hidden="true"></span>
              <span>{runningText}</span>
            </div>
          {/if}
          {#if pdf.current}<PdfViewer
              bind:this={viewer}
              onsource={goToSource}
            />{:else if !running}<p>
              {t("pdf.empty")}
            </p>{/if}
        </div>
        {#if logsOpen}
          <div class="log-panel"><LogPanel /></div>
        {/if}
      </section>
    </div>
  </div>
</div>

{#if paletteOpen}
  <CommandPalette onclose={() => (paletteOpen = false)} />
{/if}

{#if quickOpen}
  <QuickOpenDialog onclose={() => (quickOpen = false)} />
{/if}

{#if outlineJumpOpen}
  <OutlineJumpDialog
    outline={projectIndex(projectId)?.data?.outline}
    onclose={() => (outlineJumpOpen = false)}
  />
{/if}

{#if goToLineOpen}
  <GoToLineDialog onclose={() => (goToLineOpen = false)} />
{/if}

{#if wrapEnvOpen}
  <WrapEnvironmentDialog
    onwrap={(env) => editorPane?.wrapEnvironment(env)}
    onclose={() => (wrapEnvOpen = false)}
  />
{/if}

{#if qaOpen}
  <DocsQaDialog onclose={() => (qaOpen = false)} />
{/if}

{#if shareOpen}
  <ShareDialog onclose={() => (shareOpen = false)} />
{/if}

{#if identityOpen || collab.needsName}
  <IdentityPromptDialog
    initialName={collab.displayName || collab.suggestedName}
    onclose={() => {
      identityOpen = false;
      collab.needsName = false;
    }}
  />
{/if}

<style>
  .screen {
    display: grid;
    grid-template-rows: 42px minmax(0, 1fr);
    height: 100vh;
  }

  header {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0 10px;
    background: var(--bg);
    border-bottom: 1px solid var(--border);
  }

  .brand-home {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    padding: 0;
    border: 0;
    border-radius: 6px;
    background: transparent;
    cursor: pointer;
    transition:
      background-color 120ms ease,
      transform 120ms ease;
  }

  .brand-home:hover {
    background: var(--panel);
  }

  .brand-home:active {
    transform: scale(0.95);
  }

  .title {
    display: flex;
    flex: 1;
    align-items: center;
    justify-content: center;
    gap: 8px;
  }

  .user-pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 28px;
    padding: 0 10px;
    border: 1px solid var(--border-strong);
    border-radius: 999px;
    background: var(--panel);
    color: var(--text);
    font: inherit;
    font-size: 12px;
    cursor: pointer;
  }

  .user-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .compiling {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    color: var(--text-muted);
    margin-inline: 4px;
  }

  .pdf-compiling {
    position: absolute;
    top: 10px;
    right: 12px;
    z-index: 4;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 4px 10px;
    border: 1px solid var(--border-strong);
    border-radius: 999px;
    background: var(--bg);
    color: var(--text);
    font-size: 12px;
    box-shadow: 0 2px 8px rgb(0 0 0 / 0.12);
    pointer-events: none;
  }

  .spinner {
    width: 12px;
    height: 12px;
    border: 2px solid var(--border-strong);
    border-top-color: var(--accent);
    border-radius: 50%;
    animation: tinteiro-spin 0.75s linear infinite;
    flex-shrink: 0;
  }

  @keyframes tinteiro-spin {
    to {
      transform: rotate(360deg);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .spinner {
      animation: none;
    }
  }

  .body,
  .work {
    display: grid;
    /* Without a zero minimum, a wide PDF would push the panes out of the window. */
    grid-template-rows: minmax(0, 1fr);
    min-height: 0;
    min-width: 0;
  }

  nav {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    padding-top: 8px;
    background: var(--bg);
    border-right: 1px solid var(--border);
  }

  aside {
    display: flex;
    flex-direction: column;
    min-height: 0;
    background: var(--panel);
  }

  .sidebar {
    display: none;
    flex-direction: column;
    flex: 1;
    min-height: 0;
    min-width: 0;
  }

  .sidebar.shown {
    display: flex;
  }

  .pdf {
    position: relative;
    min-width: 0;
    min-height: 0;
    overflow: hidden;
    background: var(--panel);
    color: var(--text-faint);
  }

  .pdf.with-logs {
    display: grid;
    grid-template-rows: minmax(0, 3fr) minmax(0, 2fr);
  }

  .pdf-divider {
    position: relative;
    display: flex;
    z-index: 1;
  }

  .sync-actions {
    position: absolute;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    display: grid;
    background: var(--surface-elevated);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-md);
    box-shadow: var(--shadow-sm);
  }

  p {
    margin: 24px;
    text-align: center;
  }

  .preview {
    height: 100%;
  }
  .covered {
    visibility: hidden;
  }

  .log-panel {
    position: absolute;
    inset: 0;
  }

  .with-logs .log-panel {
    position: static;
    min-height: 0;
    border-top: 1px solid var(--border-strong);
  }

  .logs {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 28px;
    padding: 0 9px;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-sm);
    background: var(--editor);
    color: var(--text);
    font: inherit;
    font-weight: 500;
    cursor: pointer;
    box-shadow: var(--shadow-xs);
    transition:
      background-color var(--ease),
      border-color var(--ease);
  }

  .logs:hover {
    background: var(--bg-subtle);
  }

  .logs[aria-pressed="true"] {
    background: var(--accent-soft);
    border-color: color-mix(in srgb, var(--accent) 40%, var(--border-strong));
  }
  .error-badge {
    border-radius: 999px;
    padding: 0 5px;
    color: var(--error);
    background: color-mix(in srgb, var(--error) 14%, var(--editor));
    font-weight: 700;
    font-variant-numeric: tabular-nums;
  }

  .result {
    color: var(--text-muted);
    font-size: 12px;
    font-variant-numeric: tabular-nums;
  }
</style>
