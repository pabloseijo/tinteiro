<script lang="ts">
  let { label, onmove }: { label: string; onmove: (clientX: number) => void } = $props();

  let dragging = $state(false);
</script>

<div
  class="splitter"
  class:dragging
  role="separator"
  aria-orientation="vertical"
  aria-label={label}
  onpointerdown={(event) => {
    dragging = true;
    event.currentTarget.setPointerCapture(event.pointerId);
  }}
  onpointermove={(event) => dragging && onmove(event.clientX)}
  onpointerup={() => (dragging = false)}
></div>

<style>
  .splitter {
    width: 4px;
    cursor: col-resize;
    background: var(--border);
  }

  .splitter:hover,
  .dragging {
    background: var(--accent);
  }
</style>
