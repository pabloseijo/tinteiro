<script lang="ts">
  import { t } from "../i18n/index.svelte";
  import {
    collab,
    createSharedRoom,
    leaveSharedRoom,
    remotePeers,
    syncCollab,
  } from "../state/collab.svelte";
  import { readSyncServerUrl, setSyncServerUrl } from "../state/collabUtils";
  import Badge from "./Badge.svelte";
  import Button from "./Button.svelte";
  import Dialog from "./Dialog.svelte";

  let { onclose }: { onclose: () => void } = $props();

  let serverUrl = $state(readSyncServerUrl());
  let copiedRole = $state<string | null>(null);

  async function startSharing() {
    setSyncServerUrl(serverUrl);
    await createSharedRoom(serverUrl);
  }

  async function copyLink(role: string, link: string | null) {
    if (!link) return;
    try {
      await navigator.clipboard.writeText(link);
      copiedRole = role;
      setTimeout(() => {
        if (copiedRole === role) copiedRole = null;
      }, 2000);
    } catch {
      // Clipboard may be restricted in headless contexts.
    }
  }
</script>

<Dialog title={t("share.title")} {onclose}>
  {#if !collab.status}
    <div class="form">
      <p class="muted">{t("share.intro")}</p>
      <label>
        {t("share.serverUrl")}
        <input bind:value={serverUrl} placeholder="https://sync.example.org" />
      </label>
    </div>
  {:else}
    <div class="form">
      <div class="status-row">
        <Badge>{collab.status.role}</Badge>
        <span class="muted">{collab.status.server_url}</span>
      </div>

      {#if collab.status.editor_link || collab.status.commenter_link || collab.status.viewer_link}
        <div class="links">
          {#if collab.status.editor_link}
            <div class="link-row">
              <span>{t("share.role.editor")}</span>
              <Button onclick={() => void copyLink("editor", collab.status?.editor_link ?? null)}>
                {copiedRole === "editor" ? t("share.copied") : t("share.copyLink")}
              </Button>
            </div>
          {/if}
          {#if collab.status.commenter_link}
            <div class="link-row">
              <span>{t("share.role.commenter")}</span>
              <Button
                onclick={() => void copyLink("commenter", collab.status?.commenter_link ?? null)}
              >
                {copiedRole === "commenter" ? t("share.copied") : t("share.copyLink")}
              </Button>
            </div>
          {/if}
          {#if collab.status.viewer_link}
            <div class="link-row">
              <span>{t("share.role.viewer")}</span>
              <Button onclick={() => void copyLink("viewer", collab.status?.viewer_link ?? null)}>
                {copiedRole === "viewer" ? t("share.copied") : t("share.copyLink")}
              </Button>
            </div>
          {/if}
        </div>
      {/if}

      {#if remotePeers.size > 0}
        <div class="peers">
          <span class="muted">{t("share.onlinePeers")}</span>
          <div class="peer-chips">
            {#each remotePeers.values() as peer (peer.peer_id)}
              <span class="peer-chip" style:border-color={peer.color}>{peer.display_name}</span>
            {/each}
          </div>
        </div>
      {/if}
    </div>
  {/if}

  {#snippet actions()}
    {#if !collab.status}
      <Button onclick={onclose}>{t("dialog.cancel")}</Button>
      <Button
        variant="primary"
        disabled={collab.syncing || !serverUrl.trim()}
        onclick={startSharing}
      >
        {collab.syncing ? t("share.syncing") : t("share.create")}
      </Button>
    {:else}
      <Button onclick={() => void leaveSharedRoom()}>{t("share.leave")}</Button>
      <Button disabled={collab.syncing} onclick={() => void syncCollab()}>
        {collab.syncing ? t("share.syncing") : t("share.syncNow")}
      </Button>
      <Button variant="primary" onclick={onclose}>{t("cm.close")}</Button>
    {/if}
  {/snippet}
</Dialog>

<style>
  .form {
    display: grid;
    gap: 10px;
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

  .status-row {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .links {
    display: grid;
    gap: 6px;
  }

  .link-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    font-size: 13px;
  }

  .peers {
    display: grid;
    gap: 4px;
  }

  .peer-chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .peer-chip {
    padding: 2px 8px;
    border: 1px solid var(--border-strong);
    border-radius: 999px;
    font-size: 12px;
  }
</style>
