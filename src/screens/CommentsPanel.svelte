<script lang="ts">
  import { t } from "../i18n/index.svelte";
  import type { Comment } from "../ipc/bindings/Comment";
  import {
    commentsAdd,
    commentsDelete,
    commentsList,
    commentsToggleResolved,
  } from "../ipc/comments";
  import { collab } from "../state/collab.svelte";
  import { buffers, editor, openSource } from "../state/editor.svelte";
  import { promptText, showError } from "../state/feedback.svelte";
  import Badge from "../ui/Badge.svelte";
  import Button from "../ui/Button.svelte";
  import IconButton from "../ui/IconButton.svelte";

  let { project, visible }: { project: string; visible: boolean } = $props();

  let items = $state<Comment[]>([]);
  let token = 0;

  async function refresh(): Promise<void> {
    const mine = ++token;
    try {
      const list = await commentsList(project);
      if (mine === token) items = list;
    } catch (error) {
      if (mine === token) showError(error);
    }
  }

  async function addHere(): Promise<void> {
    const file = editor.active;
    const buffer = file ? buffers.get(file) : undefined;
    if (!file || !buffer) {
      showError({ message_key: "comments.noActiveFile" });
      return;
    }
    const line = buffer.state.doc.lineAt(buffer.state.selection.main.head).number;
    const body = await promptText(t("comments.addTitle", { path: file, line }), t("comments.add"));
    if (!body) return;
    try {
      await commentsAdd(project, file, line, body, collab.displayName || null);
      await refresh();
    } catch (error) {
      showError(error);
    }
  }

  async function toggle(comment: Comment): Promise<void> {
    try {
      await commentsToggleResolved(project, comment.id);
      await refresh();
    } catch (error) {
      showError(error);
    }
  }

  async function remove(comment: Comment): Promise<void> {
    try {
      await commentsDelete(project, comment.id);
      await refresh();
    } catch (error) {
      showError(error);
    }
  }

  $effect(() => {
    if (visible) void refresh();
  });
</script>

<div class="head">
  <span>{t("comments.title")}</span>
  <span class="tools">
    <IconButton icon="plus" label={t("comments.add")} onclick={addHere} />
    <IconButton icon="refresh" label={t("comments.refresh")} onclick={refresh} />
  </span>
</div>

<div class="list">
  {#each items as comment (comment.id)}
    <article class="card" class:resolved={comment.resolved}>
      <button type="button" class="loc" onclick={() => void openSource(comment.rel, comment.line)}>
        <span class="path">{comment.rel}:{comment.line}</span>
        {#if comment.author}<Badge>{comment.author}</Badge>{/if}
        {#if comment.detached}<Badge>{t("comments.detached")}</Badge>{/if}
      </button>
      {#if comment.quote}
        <code class="quote">{comment.quote}</code>
      {/if}
      <p class="body">{comment.body}</p>
      <div class="actions">
        <Button onclick={() => toggle(comment)}>
          {t(comment.resolved ? "comments.reopen" : "comments.resolve")}
        </Button>
        <IconButton icon="trash" label={t("comments.delete")} onclick={() => remove(comment)} />
      </div>
    </article>
  {:else}
    <p class="empty">{t("comments.empty")}</p>
  {/each}
</div>

<style>
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 36px;
    padding: 0 8px 0 12px;
    color: var(--text-muted);
    font-weight: 600;
    border-bottom: 1px solid var(--border);
  }

  .tools {
    display: flex;
    gap: 2px;
  }

  .list {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 8px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .card {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--editor);
  }

  .card.resolved {
    opacity: 0.65;
  }

  .loc {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--link);
    font: inherit;
    font-size: 12px;
    font-weight: 600;
    text-align: left;
    cursor: pointer;
  }

  .path {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .quote {
    padding: 3px 6px;
    border-left: 2px solid var(--border-strong);
    background: var(--panel);
    color: var(--text-muted);
    font-family: "JetBrains Mono", ui-monospace, monospace;
    font-size: 11px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .body {
    margin: 0;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .actions {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .empty {
    margin: 0;
    padding: 12px;
    color: var(--text-faint);
    font-size: 12px;
  }
</style>
