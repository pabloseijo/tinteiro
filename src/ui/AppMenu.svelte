<script lang="ts">
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { LANGUAGES, language, setLanguage, t } from "../i18n/index.svelte";
  import { editorSettings, toggleAutosave } from "../state/editor.svelte";
  import { showError } from "../state/feedback.svelte";
  import { readThemeSetting, setTheme, type ThemeSetting } from "../state/theme";
  import Button from "./Button.svelte";
  import Dialog from "./Dialog.svelte";
  import IconButton from "./IconButton.svelte";
  import Menu, { below, type MenuItem } from "./Menu.svelte";

  let menu = $state<{ x: number; y: number; items: MenuItem[] } | null>(null);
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

  function open(event: MouseEvent) {
    const current = readThemeSetting();
    const themes: ThemeSetting[] = ["light", "dark", "system"];
    menu = {
      ...below(event.currentTarget as Element),
      items: [
        { label: t("help.docs"), icon: "book", onclick: openDocs },
        { label: t("help.offline"), icon: "fileText", onclick: () => (guideOpen = true) },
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
{#if menu}
  <Menu {...menu} onclose={() => (menu = null)} />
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
