<script lang="ts">
  import { ChangeSet, EditorState } from "@codemirror/state";
  import { openSearchPanel } from "@codemirror/search";
  import { EditorView } from "@codemirror/view";
  import { onMount } from "svelte";
  import { t, type Key } from "../i18n/index.svelte";
  import type { Buffer } from "../state/editor.svelte";
  import { editing, editingExtensions, phrases, setFoldLines } from "./setup";

  let { buffer }: { buffer: Buffer } = $props();
  let host: HTMLDivElement;
  let view = $state.raw<EditorView>();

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
    const current = new EditorView({
      state: buffer.state,
      parent: host,
      dispatchTransactions(transactions, target) {
        target.update(transactions);
        buffer.update(target.state);
      },
    });
    view = current;
    buffer.publishFolds = (lines) => current.dispatch({ effects: setFoldLines.of(lines) });
    buffer.publishReload = () => {
      const before = current.state.doc.length;
      const after = buffer.state.doc.length;
      const snapshot = current.scrollSnapshot();
      // Keep the viewport at the same document offset and clamp it if the file became shorter.
      const offsetMap = ChangeSet.of(
        {
          from: Math.min(before, after),
          to: before,
          insert: after > before ? buffer.state.doc.slice(before) : "",
        },
        before,
      );
      current.setState(buffer.state);
      const scroll = snapshot.map(offsetMap);
      if (scroll) current.dispatch({ effects: scroll });
    };
    current.scrollDOM.scrollTop = buffer.scroll.top;
    current.scrollDOM.scrollLeft = buffer.scroll.left;
    current.focus();
    return () => {
      buffer.publishFolds = undefined;
      buffer.publishReload = undefined;
      buffer.scroll.top = current.scrollDOM.scrollTop;
      buffer.scroll.left = current.scrollDOM.scrollLeft;
      current.destroy();
    };
  });

  $effect(() => {
    view?.dispatch({
      effects: editing.reconfigure(editingExtensions(buffer.readOnly || buffer.locked)),
    });
  });

  $effect(() => {
    const messages = Object.fromEntries(
      Object.entries(labels).map(([name, key]) => [name, t(key)]),
    );
    view?.dispatch({
      effects: phrases.reconfigure(EditorState.phrases.of(messages)),
    });
  });

  export function search(): void {
    if (view) openSearchPanel(view);
  }
</script>

<div class="host" bind:this={host}></div>

<style>
  .host {
    height: 100%;
    min-width: 0;
    min-height: 0;
  }
</style>
