<script lang="ts">
  import { getAppInfo } from "./ipc/app";

  const info = getAppInfo();
</script>

<main>
  <h1>Tinteiro</h1>
  {#await info then value}
    <p class="version">Version {value.version}</p>
  {:catch}
    <p class="version">Version unavailable</p>
  {/await}
</main>

<style>
  main {
    display: grid;
    place-content: center;
    height: 100vh;
    gap: 4px;
    text-align: center;
  }

  h1 {
    margin: 0;
    font-size: 20px;
    font-weight: 600;
  }

  .version {
    margin: 0;
    color: var(--text-muted);
  }
</style>
