<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { onMount } from "svelte";
  import { onDeepLink, takePendingDeepLink } from "./ipc/app";
  import { onFsChanged } from "./ipc/files";
  import ProjectList from "./screens/ProjectList.svelte";
  import { scheduleCompile, stopCompile } from "./state/compile.svelte";
  import { queueDeepLink } from "./state/deepLink.svelte";
  import { filesChanged, stopEditor } from "./state/editor.svelte";
  import { refreshProjects } from "./state/projects.svelte";
  import { closeProject, reloadTree, session } from "./state/session.svelte";
  import { checkUpdate, checksAtStartup } from "./state/update.svelte";
  import Feedback from "./ui/Feedback.svelte";

  const loadEditor = () => import("./screens/EditorScreen.svelte").then((module) => module.default);

  async function handleIncomingDeepLink(raw: string): Promise<void> {
    if (!queueDeepLink(raw)) return;
    if (session.project) {
      if (await stopEditor()) {
        await stopCompile();
        await closeProject();
      }
    }
  }

  onMount(() => {
    // Offline or no release yet: stay quiet; Preferences reports the error on demand.
    if (checksAtStartup()) void checkUpdate().catch(() => {});
    const stop = onFsChanged((event) => {
      filesChanged(event);
      if (event.project === session.project?.id) {
        reloadTree();
        scheduleCompile(event.project);
      }
    });
    const stopDeep = onDeepLink((url) => {
      void handleIncomingDeepLink(url);
    });
    void takePendingDeepLink().then((url) => {
      if (url) void handleIncomingDeepLink(url);
    });
    const stopClose = getCurrentWindow().onCloseRequested(async (event) => {
      if (!(await stopEditor())) event.preventDefault();
      else await stopCompile();
    });
    return () => {
      void stop.then((unlisten) => unlisten());
      void stopDeep.then((unlisten) => unlisten());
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
