<script lang="ts">
  let { size = 20 }: { size?: number } = $props();
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 128 128"
  fill="none"
  aria-hidden="true"
  class="brand-mark"
>
  <defs>
    <linearGradient id="t-bg" x1="16" y1="8" x2="112" y2="120" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#1E2B4D" />
      <stop offset="100%" stop-color="#101526" />
    </linearGradient>
    <linearGradient id="t-nib" x1="64" y1="22" x2="64" y2="96" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#F8FAFC" />
      <stop offset="55%" stop-color="#C7DCFF" />
      <stop offset="100%" stop-color="#3B82F6" />
    </linearGradient>
    <linearGradient id="t-drop" x1="64" y1="90" x2="64" y2="112" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#60A5FA" />
      <stop offset="100%" stop-color="#1D4ED8" />
    </linearGradient>
  </defs>
  <rect
    x="6"
    y="6"
    width="116"
    height="116"
    rx="28"
    fill="url(#t-bg)"
    stroke="#334570"
    stroke-width="2"
  />
  <path d="M44 24H84L92 48L64 94L36 48L44 24Z" fill="url(#t-nib)" />
  <path d="M64 58V94" stroke="#101526" stroke-width="3.5" stroke-linecap="round" />
  <circle cx="64" cy="54" r="5.5" fill="#101526" />
  <path d="M40 36H88" stroke="#1E2B4D" stroke-width="3" stroke-opacity="0.45" />
  <path
    d="M64 98C64 98 55 106.5 55 111C55 115.97 59.03 120 64 120C68.97 120 73 115.97 73 111C73 106.5 64 98 64 98Z"
    fill="url(#t-drop)"
    transform="translate(0 -9) scale(0.92) translate(5.5 8)"
  />
</svg>

<style>
  .brand-mark {
    display: block;
    flex-shrink: 0;
  }
</style>
