<script lang="ts">
  let { name, size = 16 }: { name: string; size?: number } = $props();
  const paths: Record<string, string> = {
    play: "M5 3.5v9l8-4.5z",
    stop: "M4 4h8v8H4z",
    pause: "M4.5 3.5h2.5v9H4.5zM9 3.5h2.5v9H9z",
    prev: "M4 3v10M13 3.5v9L6 8z",
    next: "M12 3v10M3 3.5v9L10 8z",
    cycle: "M3 8a5 5 0 0 1 8.5-3.5L13 6M13 8a5 5 0 0 1-8.5 3.5L3 10M13 3v3h-3M3 13v-3h3",
    transition: "M2 11h4l4-6h4M11 3l3 2-3 2",
    plus: "M8 3v10M3 8h10",
    sun: "M8 5.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5zM8 1.5v1.5M8 13v1.5M1.5 8H3M13 8h1.5M3.4 3.4l1 1M11.6 11.6l1 1M3.4 12.6l1-1M11.6 4.4l1-1",
    moon: "M13 9.5A5.5 5.5 0 0 1 6.5 3 5.5 5.5 0 1 0 13 9.5z",
    gear: "M8 5.8a2.2 2.2 0 1 0 0 4.4 2.2 2.2 0 0 0 0-4.4zM8 1.5l1.2 1.8 2.1-.5.4 2.1 1.8 1.2L12.4 8l1.1 1.9-1.8 1.2-.4 2.1-2.1-.5L8 14.5l-1.2-1.8-2.1.5-.4-2.1-1.8-1.2L3.6 8 2.5 6.1l1.8-1.2.4-2.1 2.1.5z",
    disc: "M8 1.5a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13zM8 6.5a1.5 1.5 0 1 0 0 3 1.5 1.5 0 0 0 0-3z",
    check: "M3 8.5l3 3 7-7",
    x: "M4 4l8 8M12 4l-8 8",
    warn: "M8 2l6.5 11.5h-13zM8 6.5v3.2M8 11.5v.5",
    volume: "M2.5 6h2.5l3.5-3v10L5 10H2.5zM11 5.5a3.5 3.5 0 0 1 0 5M12.8 3.8a6 6 0 0 1 0 8.4",
    snap: "M3 13V3M13 13V3M6 8h4M8 6v4",
    ripple: "M2 8h3M5 5.5v5M8 8h6M11 5.5L14 8l-3 2.5",
    follow: "M8 2v12M4 6l4-4 4 4",
    zoomin: "M7 2.5a4.5 4.5 0 1 0 0 9 4.5 4.5 0 0 0 0-9zM10.3 10.3L14 14M5 7h4M7 5v4",
    zoomout: "M7 2.5a4.5 4.5 0 1 0 0 9 4.5 4.5 0 0 0 0-9zM10.3 10.3L14 14M5 7h4",
    fit: "M2 5V2h3M11 2h3v3M14 11v3h-3M5 14H2v-3",
    taller: "M8 2v12M5.5 4.5L8 2l2.5 2.5M5.5 11.5L8 14l2.5-2.5",
    shorter: "M8 1.5V6M5.5 3.5L8 6l2.5-2.5M8 14.5V10M5.5 12.5L8 10l2.5 2.5M3 8h10",
    export: "M8 10V2M5 5l3-3 3 3M3 9v5h10V9",
    link: "M6.5 9.5l3-3M7 4.5l1-1a2.5 2.5 0 0 1 3.5 3.5l-1 1M9 11.5l-1 1A2.5 2.5 0 0 1 4.5 9l1-1",
    pen: "M10.5 3l2.5 2.5L6 12.5 3 13l.5-3zM9 4.5L11.5 7",
  };
</script>

<svg width={size} height={size} viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
  <path d={paths[name]} fill={["play", "stop", "pause"].includes(name) ? "currentColor" : "none"} />
</svg>
