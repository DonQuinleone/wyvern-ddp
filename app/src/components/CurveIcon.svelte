<script lang="ts">
  import { curvePath } from "../lib/fades";
  import type { Fade } from "../lib/types";

  let { fade, out = false, width = 22, height = 16 }: { fade: Fade; out?: boolean; width?: number; height?: number } = $props();
  const d = $derived(curvePath(fade, width, height, out));
</script>

<svg {width} {height} viewBox="0 0 {width} {height}" aria-hidden="true">
  <path class="base" d="M1 {height - 1}H{width - 1}" />
  <path class="curve" {d} />
</svg>

<style>
  svg {
    display: block;
    flex: none;
    overflow: visible;
  }
  path {
    fill: none;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .base {
    stroke: currentColor;
    stroke-width: 1;
    opacity: 0.25;
  }
  .curve {
    stroke: currentColor;
    stroke-width: 1.5;
  }
</style>
