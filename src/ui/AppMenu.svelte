<script lang="ts">
  import { save } from "@tauri-apps/plugin-dialog";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { commands } from "../commands/registry";
  import { LANGUAGES, language, setLanguage, t } from "../i18n/index.svelte";
  import { exportOutputs, exportPdf, exportZip } from "../ipc/projects";
  import { editorSettings, toggleAutosave } from "../state/editor.svelte";
  import { projectIndex } from "../state/index.svelte";
  import { pdf } from "../state/pdf.svelte";
  import { session } from "../state/session.svelte";
  import { showError } from "../state/feedback.svelte";
  import { readThemeSetting, setTheme, type ThemeSetting } from "../state/theme";
  import Button from "./Button.svelte";
  import Dialog from "./Dialog.svelte";
  import DocsQaDialog from "./DocsQaDialog.svelte";
  import IconButton from "./IconButton.svelte";
  import Menu, { below, type MenuItem } from "./Menu.svelte";
  import PreferencesDialog from "./PreferencesDialog.svelte";

  let menu = $state<{ x: number; y: number; items: MenuItem[] } | null>(null);
  let prefsOpen = $state(false);
  let qaOpen = $state(false);
  let wordsOpen = $state(false);
  const counted = $derived(session.project ? projectIndex(session.project.id)?.data : undefined);
  const beforeSections = $derived(
    counted ? counted.words - counted.outline.reduce((sum, section) => sum + section.words, 0) : 0,
  );
  let guideOpen = $state(false);
  const docs = "https://pabloseijo.github.io/tinteiro/";
  const example = String.raw`\documentclass{article}
\begin{document}
Hello from Tinteiro!
\end{document}`;

  function openDocs() {
    const locale = language.current;
    void openUrl(locale === "en" ? docs : `${docs}${locale}/`).catch(() =>
      showError(new Error(t("help.openFailed"))),
    );
  }

  async function downloadPdf() {
    const proj = session.project;
    const current = pdf.current;
    if (!proj || !current) return;
    try {
      const dest = await save({
        defaultPath: `${proj.name}.pdf`,
        filters: [{ name: "PDF", extensions: ["pdf"] }],
      });
      if (dest) await exportPdf(proj.id, current.compile, dest);
    } catch (error) {
      showError(error);
    }
  }

  async function downloadOutputs() {
    const proj = session.project;
    const current = pdf.current;
    if (!proj || !current) return;
    try {
      const dest = await save({
        defaultPath: `${proj.name}-output.zip`,
        filters: [{ name: "ZIP", extensions: ["zip"] }],
      });
      if (dest) await exportOutputs(proj.id, current.compile, dest);
    } catch (error) {
      showError(error);
    }
  }

  async function downloadZip() {
    const proj = session.project;
    if (!proj) return;
    try {
      const dest = await save({
        defaultPath: `${proj.name}.zip`,
        filters: [{ name: "ZIP", extensions: ["zip"] }],
      });
      if (dest) await exportZip(proj.id, dest);
    } catch (error) {
      showError(error);
    }
  }

  function open(event: MouseEvent) {
    const current = readThemeSetting();
    const themes: ThemeSetting[] = ["light", "dark", "system"];
    menu = {
      ...below(event.currentTarget as Element),
      items: [
        ...(session.project
          ? [
              {
                label: t("palette.title"),
                icon: "search",
                onclick: () => void commands.execute("palette.open"),
              } as const,
            ]
          : []),
        { label: t("prefs.title"), icon: "settings", onclick: () => (prefsOpen = true) },
        { label: t("qa.title"), icon: "search", onclick: () => (qaOpen = true) },
        { label: t("help.docs"), icon: "book", onclick: openDocs },
        { label: t("help.offline"), icon: "fileText", onclick: () => (guideOpen = true) },
        ...(counted
          ? [
              {
                label: t("words.title"),
                icon: "fileText",
                onclick: () => (wordsOpen = true),
              } as const,
            ]
          : []),
        ...(session.project
          ? [
              {
                label: t("archive.exportZip"),
                icon: "folder",
                onclick: () => void downloadZip(),
              } as const,
            ]
          : []),
        ...(session.project && pdf.current
          ? [
              {
                label: t("archive.downloadPdf"),
                icon: "file",
                onclick: () => void downloadPdf(),
              } as const,
              {
                label: t("archive.downloadOutputs"),
                icon: "folder",
                onclick: () => void downloadOutputs(),
              } as const,
            ]
          : []),
        "separator",
        ...themes.map((setting) => ({
          label: `${t("menu.theme")}: ${t(`theme.${setting}`)}`,
          checked: current === setting,
          onclick: () => setTheme(setting),
        })),
        "separator",
        { label: t("editor.autosave"), checked: editorSettings.autosave, onclick: toggleAutosave },
        "separator",
        {
          label: `${t("menu.language")}: ${t("language.auto")}`,
          checked: language.override === null,
          onclick: () => setLanguage(null),
        },
        ...LANGUAGES.map(({ id, name }) => ({
          label: `${t("menu.language")}: ${name}`,
          checked: language.override === id,
          onclick: () => setLanguage(id),
        })),
      ],
    };
  }
</script>

<IconButton icon="menu" label={t("topbar.menu")} onclick={open} />
{#if prefsOpen}
  <PreferencesDialog onclose={() => (prefsOpen = false)} />
{/if}

{#if qaOpen}
  <DocsQaDialog onclose={() => (qaOpen = false)} />
{/if}

{#if menu}
  <Menu {...menu} onclose={() => (menu = null)} />
{/if}

{#if wordsOpen && counted}
  <Dialog title={t("words.title")} onclose={() => (wordsOpen = false)}>
    <p>{t("words.total", { count: counted.words })}</p>
    <table>
      <tbody>
        {#if beforeSections}
          <tr>
            <td>{t("words.before")}</td>
            <td class="count">{beforeSections}</td>
          </tr>
        {/if}
        {#each counted.outline as section, index (index)}
          <tr>
            <td style:padding-inline-start="{section.level * 12}px">{section.title}</td>
            <td class="count">{section.words}</td>
          </tr>
        {/each}
      </tbody>
    </table>
    {#snippet actions()}
      <Button onclick={() => (wordsOpen = false)}>{t("cm.close")}</Button>
    {/snippet}
  </Dialog>
{/if}

{#if guideOpen}
  <Dialog title={t("help.offline")} onclose={() => (guideOpen = false)}>
    <ol>
      <li>{t("help.create")}</li>
      <li>{t("help.open")}</li>
      <li>{t("help.compile")}</li>
    </ol>
    <pre><code>{example}</code></pre>
    <p>{t("help.download")}</p>
    {#snippet actions()}
      <Button onclick={() => (guideOpen = false)}>{t("cm.close")}</Button>
    {/snippet}
  </Dialog>
{/if}

<style>
  table {
    width: 100%;
    border-collapse: collapse;
  }

  td {
    padding: 3px 0;
    border-bottom: 1px solid var(--border);
  }

  .count {
    text-align: end;
    font-variant-numeric: tabular-nums;
  }

  ol {
    margin: 0 0 12px;
    padding-inline-start: 20px;
  }

  li + li {
    margin-top: 6px;
  }

  pre {
    overflow: auto;
    padding: 8px;
    border-radius: 6px;
    background: var(--panel);
    user-select: text;
  }

  p {
    margin: 0;
  }
</style>
