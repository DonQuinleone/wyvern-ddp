<script lang="ts" module>
  export type MenuItem =
    | { sep: true }
    | { sep?: false; label: string; action: () => void; disabled?: boolean; shortcut?: string };
</script>

<script lang="ts">
  import { onMount } from "svelte";

  let { x, y, items, onclose }: { x: number; y: number; items: MenuItem[]; onclose: () => void } = $props();
  let el: HTMLDivElement;
  let pos = $state({ x: 0, y: 0 });

  onMount(() => {
    const r = el.getBoundingClientRect();
    pos = { x: Math.min(x, window.innerWidth - r.width - 6), y: Math.min(y, window.innerHeight - r.height - 6) };
    el.querySelector<HTMLButtonElement>("button:not(:disabled)")?.focus();
    const away = (e: MouseEvent) => {
      if (!el.contains(e.target as Node)) onclose();
    };
    const key = (e: KeyboardEvent) => {
      if (e.key === "Escape") onclose();
    };
    setTimeout(() => window.addEventListener("mousedown", away));
    window.addEventListener("keydown", key);
    return () => {
      window.removeEventListener("mousedown", away);
      window.removeEventListener("keydown", key);
    };
  });
</script>

<div class="menu" bind:this={el} style:left="{pos.x}px" style:top="{pos.y}px" role="menu">
  {#each items as item, i (i)}
    {#if item.sep}
      <hr />
    {:else}
      <button
        role="menuitem"
        disabled={item.disabled}
        onclick={() => {
          onclose();
          item.action();
        }}
      >
        <span>{item.label}</span>
        {#if item.shortcut}<kbd>{item.shortcut}</kbd>{/if}
      </button>
    {/if}
  {/each}
</div>

<style>
  .menu {
    position: fixed;
    z-index: 100;
    min-width: 200px;
    padding: 4px;
    background: var(--raised);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius);
    box-shadow: var(--shadow);
  }
  button {
    display: flex;
    justify-content: space-between;
    width: 100%;
    border: 0;
    background: transparent;
    text-align: left;
    padding: 5px 10px;
    min-height: 0;
  }
  button:hover:not(:disabled),
  button:focus-visible {
    background: var(--accent);
    color: var(--accent-ink);
    outline: none;
  }
  kbd {
    font-family: var(--mono);
    font-size: 11px;
    opacity: 0.7;
  }
  hr {
    border: 0;
    border-top: 1px solid var(--line);
    margin: 4px 2px;
  }
</style>
