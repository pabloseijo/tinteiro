<script lang="ts">
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { LANGUAGES, language, setLanguage, t, type Locale } from "../i18n/index.svelte";
  import type { CompileEngine } from "../ipc/bindings/CompileEngine";
  import { compileEngines, readDefaultEngine, setDefaultEngine } from "../state/compile.svelte";
  import { readSyncServerUrl, setSyncServerUrl } from "../state/collabUtils";
  import { editorSettings, toggleAutosave } from "../state/editor.svelte";
  import { showError } from "../state/feedback.svelte";
  import { projects, updateTrashRetention } from "../state/projects.svelte";
  import { readThemeSetting, setTheme, type ThemeSetting } from "../state/theme";
  import Button from "./Button.svelte";
  import Dialog from "./Dialog.svelte";

  let { onclose }: { onclose: () => void } = $props();

  const docsBase = "https://pabloseijo.github.io/tinteiro/";
  const themes: ThemeSetting[] = ["light", "dark", "system"];

  let themeChoice = $state<ThemeSetting>(readThemeSetting());
  let defaultEngine = $state<CompileEngine>(readDefaultEngine());
  let syncServer = $state<string>(readSyncServerUrl());

  function openPortal(path = ""): void {
    const locale = language.current;
    const prefix = locale === "en" ? docsBase : `${docsBase}${locale}/`;
    void openUrl(`${prefix}${path}`).catch(() => showError(new Error(t("help.openFailed"))));
  }

  function onThemeChange(value: ThemeSetting): void {
    themeChoice = value;
    setTheme(value);
  }

  function onLanguageChange(value: string): void {
    setLanguage(value === "auto" ? null : (value as Locale));
  }

  function onEngineChange(value: CompileEngine): void {
    defaultEngine = value;
    setDefaultEngine(value);
  }
</script>

<Dialog title={t("prefs.title")} {onclose}>
  <div class="prefs">
    <label class="row">
      <span>{t("menu.theme")}</span>
      <select
        value={themeChoice}
        onchange={(e) =>
          onThemeChange((e.currentTarget as HTMLSelectElement).value as ThemeSetting)}
      >
        {#each themes as setting (setting)}
          <option value={setting}>{t(`theme.${setting}`)}</option>
        {/each}
      </select>
    </label>

    <label class="row">
      <span>{t("menu.language")}</span>
      <select
        value={language.override ?? "auto"}
        onchange={(e) => onLanguageChange((e.currentTarget as HTMLSelectElement).value)}
      >
        <option value="auto">{t("language.auto")}</option>
        {#each LANGUAGES as item (item.id)}
          <option value={item.id}>{item.name}</option>
        {/each}
      </select>
    </label>

    <label class="row">
      <span>{t("prefs.defaultEngine")}</span>
      <select
        value={defaultEngine}
        onchange={(e) =>
          onEngineChange((e.currentTarget as HTMLSelectElement).value as CompileEngine)}
      >
        {#each compileEngines as eng (eng)}
          <option value={eng}>{eng}</option>
        {/each}
      </select>
    </label>

    <label class="row">
      <span>{t("trash.retentionLabel")}</span>
      <select
        value={projects.trash.retention_days ? "30" : "off"}
        onchange={(e) =>
          void updateTrashRetention(
            (e.currentTarget as HTMLSelectElement).value === "30" ? 30 : null,
          )}
      >
        <option value="30">{t("trash.retention30")}</option>
        <option value="off">{t("trash.retentionOff")}</option>
      </select>
    </label>

    <label class="row">
      <span>{t("share.serverUrl")}</span>
      <input
        value={syncServer}
        onchange={(e) => {
          syncServer = (e.currentTarget as HTMLInputElement).value;
          setSyncServerUrl(syncServer);
        }}
        placeholder="https://sync.example.org"
      />
    </label>

    <label class="check">
      <input type="checkbox" checked={editorSettings.autosave} onchange={toggleAutosave} />
      <span>{t("editor.autosave")}</span>
    </label>

    <div class="help-links">
      <h3>{t("prefs.helpLinks")}</h3>
      <div class="links">
        <button type="button" onclick={() => openPortal("projects")}>
          {t("prefs.linkProjects")}
        </button>
        <button type="button" onclick={() => openPortal("writing")}>
          {t("prefs.linkLibrary")}
        </button>
        <button type="button" onclick={() => openPortal("projects")}>
          {t("prefs.linkTemplates")}
        </button>
        <button type="button" onclick={() => openPortal("projects")}>{t("prefs.linkTrash")}</button>
      </div>
    </div>
  </div>
  {#snippet actions()}
    <Button variant="primary" onclick={onclose}>{t("cm.close")}</Button>
  {/snippet}
</Dialog>

<style>
  .prefs {
    display: grid;
    gap: 10px;
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    font-size: 13px;
  }

  .row select,
  .row input {
    height: 28px;
    padding: 0 8px;
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    background: var(--bg);
    color: var(--text);
    font: inherit;
  }

  .check {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    cursor: pointer;
  }

  .help-links {
    margin-top: 6px;
    padding-top: 10px;
    border-top: 1px solid var(--border);
  }

  .help-links h3 {
    margin: 0 0 8px;
    font-size: 12px;
    font-weight: 600;
    color: var(--text-muted);
  }

  .links {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .links button {
    padding: 4px 8px;
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    background: var(--panel);
    color: var(--text);
    font-size: 12px;
    cursor: pointer;
  }

  .links button:hover {
    background: var(--accent-soft);
  }
</style>
