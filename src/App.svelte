<script lang="ts">
  import { onMount } from "svelte";
  import { onFsChanged } from "./ipc/files";
  import EditorScreen from "./screens/EditorScreen.svelte";
  import ProjectList from "./screens/ProjectList.svelte";
  import { refreshProjects } from "./state/projects.svelte";
  import { reloadTree, session } from "./state/session.svelte";
  import Feedback from "./ui/Feedback.svelte";

  onMount(() => {
    const stop = onFsChanged((event) => {
      if (event.project === session.project?.id) reloadTree();
    });
    return () => void stop.then((unlisten) => unlisten());
  });

  // The list is stale after a project was opened or closed, so it reloads when it comes back.
  $effect(() => {
    if (!session.project) refreshProjects();
  });
</script>

{#if session.project}
  <EditorScreen />
{:else}
  <ProjectList />
{/if}
<Feedback />
