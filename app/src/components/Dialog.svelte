<script lang="ts">
  import type { Snippet } from "svelte";
  import { onMount } from "svelte";

  let {
    title,
    onclose,
    children,
    footer,
    wide = false,
    width,
  }: { title: string; onclose: () => void; children: Snippet; footer?: Snippet; wide?: boolean; width?: number } = $props();
  let el: HTMLDivElement;

  onMount(() => {
    el.querySelector<HTMLElement>("input, select, textarea, button.primary")?.focus();
  });

  function key(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.stopPropagation();
      onclose();
    }
  }
</script>

<div class="scrim" role="presentation" onmousedown={(e) => e.target === e.currentTarget && onclose()}>
  <div class="dialog" class:wide style:width={width ? `min(${width}px, calc(100vw - 40px))` : undefined} bind:this={el} role="dialog" aria-modal="true" aria-label={title} tabindex="-1" onkeydown={key}>
    <h2>{title}</h2>
    <div class="body">{@render children()}</div>
    {#if footer}<footer>{@render footer()}</footer>{/if}
  </div>
</div>

<style>
  .scrim {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: grid;
    place-items: center;
    background: rgba(8, 10, 16, 0.45);
    animation: fade 0.12s var(--ease);
  }
  .dialog {
    width: min(520px, calc(100vw - 40px));
    max-height: calc(100vh - 80px);
    display: flex;
    flex-direction: column;
    background: var(--panel);
    border: 1px solid var(--line-strong);
    border-radius: 10px;
    box-shadow: var(--shadow);
    animation: rise 0.16s var(--ease);
    outline: none;
  }
  .dialog.wide {
    width: min(760px, calc(100vw - 40px));
  }
  h2 {
    margin: 0;
    padding: 16px 20px 8px;
    font-size: 16px;
    font-weight: 600;
  }
  .body {
    padding: 8px 20px 16px;
    overflow: auto;
  }
  footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    padding: 12px 20px;
    border-top: 1px solid var(--line);
  }
  @keyframes fade {
    from {
      opacity: 0;
    }
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(6px) scale(0.99);
    }
  }
</style>
