<script lang="ts">
  import { LANGUAGES, language, setLanguage, t } from "../i18n/index.svelte";
  import { editorSettings, toggleAutosave } from "../state/editor.svelte";
  import { readThemeSetting, setTheme, type ThemeSetting } from "../state/theme";
  import IconButton from "./IconButton.svelte";
  import Menu, { below, type MenuItem } from "./Menu.svelte";

  let menu = $state<{ x: number; y: number; items: MenuItem[] } | null>(null);

  function open(event: MouseEvent) {
    const current = readThemeSetting();
    const themes: ThemeSetting[] = ["light", "dark", "system"];
    menu = {
      ...below(event.currentTarget as Element),
      items: [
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
