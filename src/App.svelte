<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { onMount } from "svelte";
  import { onFsChanged } from "./ipc/files";
  import ProjectList from "./screens/ProjectList.svelte";
  import { scheduleCompile, stopCompile } from "./state/compile.svelte";
  import { filesChanged, stopEditor } from "./state/editor.svelte";
  import { refreshProjects } from "./state/projects.svelte";
  import { reloadTree, session } from "./state/session.svelte";
  import Feedback from "./ui/Feedback.svelte";

  const loadEditor = () => import("./screens/EditorScreen.svelte").then((module) => module.default);

  onMount(() => {
    const stop = onFsChanged((event) => {
      filesChanged(event);
      if (event.project === session.project?.id) {
        reloadTree();
        scheduleCompile(event.project);
      }
    });
    const stopClose = getCurrentWindow().onCloseRequested(async (event) => {
      if (!(await stopEditor())) event.preventDefault();
      else await stopCompile();
    });
    return () => {
      void stop.then((unlisten) => unlisten());
      void stopClose.then((unlisten) => unlisten());
    };
  });

  // The list is stale after a project was opened or closed, so it reloads when it comes back.
  $effect(() => {
    if (!session.project) refreshProjects();
  });
</script>

{#if session.project}
  {#await loadEditor() then EditorScreen}
    <EditorScreen />
  {/await}
{:else}
  <ProjectList />
{/if}
<Feedback />
