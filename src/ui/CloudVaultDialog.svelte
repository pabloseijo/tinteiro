<script lang="ts">
  import { onMount } from "svelte";
  import { t } from "../i18n/index.svelte";
  import type { VaultStatus } from "../ipc/bindings/VaultStatus";
  import {
    vaultConnect,
    vaultCreate,
    vaultDisconnect,
    vaultPullProject,
    vaultStatus,
  } from "../ipc/vault";
  import { readSyncServerUrl, setSyncServerUrl } from "../state/collabUtils";
  import { showError } from "../state/feedback.svelte";
  import { refreshProjects } from "../state/projects.svelte";
  import { openProject } from "../state/session.svelte";
  import Badge from "./Badge.svelte";
  import Button from "./Button.svelte";
  import Dialog from "./Dialog.svelte";

  let {
    onclose,
    onupdated,
    initialLink = "",
  }: { onclose: () => void; onupdated?: () => void; initialLink?: string } = $props();

  let status = $state<VaultStatus | null>(null);
  let loading = $state(true);
  let busy = $state(false);
  let mode = $state<"create" | "connect">("create");
  let serverUrl = $state(readSyncServerUrl());
  let syncLinkInput = $state("");
  let copied = $state(false);

  $effect(() => {
    if (initialLink) {
      mode = "connect";
      syncLinkInput = initialLink;
    }
  });

  async function refresh(): Promise<void> {
    loading = true;
    try {
      status = await vaultStatus();
    } catch (error) {
      showError(error);
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    void refresh();
  });

  async function handleCreate(): Promise<void> {
    if (!serverUrl.trim() || busy) return;
    busy = true;
    try {
      setSyncServerUrl(serverUrl);
      status = await vaultCreate(serverUrl);
      onupdated?.();
    } catch (error) {
      showError(error);
    } finally {
      busy = false;
    }
  }

  async function handleConnect(): Promise<void> {
    if (!syncLinkInput.trim() || busy) return;
    busy = true;
    try {
      status = await vaultConnect(syncLinkInput.trim());
      onupdated?.();
    } catch (error) {
      showError(error);
    } finally {
      busy = false;
    }
  }

  async function handlePull(roomId: string): Promise<void> {
    if (busy) return;
    busy = true;
    try {
      const snap = await vaultPullProject(roomId);
      await refreshProjects();
      onupdated?.();
      onclose();
      await openProject(snap.root);
    } catch (error) {
      showError(error);
    } finally {
      busy = false;
    }
  }

  async function handleDisconnect(): Promise<void> {
    if (busy) return;
    busy = true;
    try {
      await vaultDisconnect();
      status = null;
      onupdated?.();
    } catch (error) {
      showError(error);
    } finally {
      busy = false;
    }
  }

  async function copyLink(): Promise<void> {
    if (!status?.sync_link) return;
    try {
      await navigator.clipboard.writeText(status.sync_link);
      copied = true;
      setTimeout(() => (copied = false), 2000);
    } catch {
      // Clipboard may be restricted.
    }
  }
</script>

<Dialog title={t("vault.title")} {onclose}>
  {#if loading}
    <p class="muted">{t("vault.loading")}</p>
  {:else if !status}
    <div class="form">
      <p class="muted">{t("vault.intro")}</p>
      <div class="tabs">
        <Button
          variant={mode === "create" ? "primary" : "default"}
          onclick={() => (mode = "create")}
        >
          {t("vault.tabCreate")}
        </Button>
        <Button
          variant={mode === "connect" ? "primary" : "default"}
          onclick={() => (mode = "connect")}
        >
          {t("vault.tabConnect")}
        </Button>
      </div>
      {#if mode === "create"}
        <label>
          {t("share.serverUrl")}
          <input bind:value={serverUrl} placeholder="https://sync.example.org" />
        </label>
      {:else}
        <label>
          {t("vault.syncLinkLabel")}
          <input bind:value={syncLinkInput} placeholder="tinteiro://vault/..." />
        </label>
      {/if}
    </div>
  {:else}
    <div class="form">
      <div class="row">
        <span class="muted">{status.server_url}</span>
        <Button onclick={() => void copyLink()}>
          {copied ? t("share.copied") : t("vault.copyKey")}
        </Button>
      </div>
      <p class="muted">{t("vault.pairHint")}</p>
      {#if status.projects.length === 0}
        <p class="muted">{t("vault.empty")}</p>
      {:else}
        <div class="list">
          {#each status.projects as item (item.room_id)}
            <div class="item">
              <div class="item-info">
                <strong>{item.name}</strong>
                <Badge>{item.local_path ? t("vault.onDevice") : t("vault.cloudOnly")}</Badge>
              </div>
              {#if item.local_path}
                <Button
                  onclick={() => {
                    onclose();
                    if (item.local_path) void openProject(item.local_path);
                  }}
                >
                  {t("vault.open")}
                </Button>
              {:else}
                <Button
                  variant="primary"
                  disabled={busy}
                  onclick={() => void handlePull(item.room_id)}
                >
                  {t("vault.downloadOpen")}
                </Button>
              {/if}
            </div>
          {/each}
        </div>
      {/if}
    </div>
  {/if}

  {#snippet actions()}
    {#if !status}
      <Button onclick={onclose}>{t("dialog.cancel")}</Button>
      {#if mode === "create"}
        <Button
          variant="primary"
          disabled={busy || !serverUrl.trim()}
          onclick={() => void handleCreate()}
        >
          {t("vault.create")}
        </Button>
      {:else}
        <Button
          variant="primary"
          disabled={busy || !syncLinkInput.trim()}
          onclick={() => void handleConnect()}
        >
          {t("vault.connect")}
        </Button>
      {/if}
    {:else}
      <Button disabled={busy} onclick={() => void handleDisconnect()}>
        {t("vault.disconnect")}
      </Button>
      <Button disabled={busy} onclick={() => void refresh()}>{t("vault.refresh")}</Button>
      <Button variant="primary" onclick={onclose}>{t("cm.close")}</Button>
    {/if}
  {/snippet}
</Dialog>

<style>
  .form {
    display: grid;
    gap: 10px;
    min-width: 340px;
  }

  .tabs,
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .muted {
    margin: 0;
    color: var(--text-muted);
    font-size: 12px;
    word-break: break-all;
  }

  label {
    display: grid;
    gap: 4px;
    font-size: 12px;
    color: var(--text-muted);
  }

  input {
    height: 28px;
    padding: 0 8px;
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    background: var(--bg);
    color: var(--text);
    font: inherit;
  }

  .list {
    display: grid;
    gap: 6px;
    max-height: 240px;
    overflow: auto;
  }

  .item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 6px 8px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--panel);
  }

  .item-info {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
  }
</style>
