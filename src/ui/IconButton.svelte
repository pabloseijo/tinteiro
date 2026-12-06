<script lang="ts">
  import Icon, { type IconName } from "./Icon.svelte";
  import Tooltip from "./Tooltip.svelte";

  let {
    icon,
    label,
    active = false,
    onclick,
  }: {
    icon: IconName;
    label: string;
    active?: boolean;
    onclick?: (event: MouseEvent) => void;
  } = $props();
</script>

<Tooltip text={label}>
  <button type="button" class:active aria-label={label} {onclick}>
    <Icon name={icon} />
  </button>
</Tooltip>

<style>
  button {
    display: inline-grid;
    place-items: center;
    width: 28px;
    height: 28px;
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-muted);
    cursor: pointer;
    transition:
      background-color var(--ease),
      color var(--ease),
      transform var(--ease);
  }

  button:hover {
    background: var(--hover);
    color: var(--text);
  }

  button:active {
    transform: scale(0.95);
  }

  .active {
    background: var(--accent-soft);
    color: var(--accent);
  }

  .active:hover {
    background: var(--accent-soft);
    color: var(--accent);
  }
</style>
