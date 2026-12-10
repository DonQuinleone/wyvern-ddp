<script lang="ts">
  import { untrack } from "svelte";
  import Dialog from "./Dialog.svelte";

  let { paths, ondone }: { paths: string[]; ondone: (paths: string[] | null) => void } = $props();

  // The dialog orders its own copy; the caller only sees the result.
  let order = $state(untrack(() => [...paths]));
  let picked = $state(0);
  const name = (p: string) => p.split(/[\\/]/).pop()!;

  function move(by: -1 | 1) {
    const to = picked + by;
    if (to < 0 || to >= order.length) return;
    [order[picked], order[to]] = [order[to], order[picked]];
    picked = to;
  }

  function sortBy(key: (p: string) => string) {
    order = [...order].sort((a, b) => key(a).localeCompare(key(b), undefined, { numeric: true }));
  }

  function key(e: KeyboardEvent) {
    if (e.key === "ArrowUp" || e.key === "ArrowDown") {
      e.preventDefault();
      if (e.altKey) move(e.key === "ArrowUp" ? -1 : 1);
      else picked = Math.max(0, Math.min(order.length - 1, picked + (e.key === "ArrowUp" ? -1 : 1)));
    }
  }
</script>

<Dialog title="Order of the added files" onclose={() => ondone(null)}>
  <p class="note">Tracks are laid out in this order. Select a file and move it, or press Alt with the arrow keys.</p>
  <div class="tools">
    <button class="ghost" onclick={() => sortBy(name)}>Sort by name</button>
    <button class="ghost" onclick={() => sortBy((p) => p)}>Sort by folder</button>
    <button class="ghost" onclick={() => (order = [...order].reverse())}>Reverse</button>
    <span style="flex:1"></span>
    <button class="ghost" disabled={picked === 0} onclick={() => move(-1)} title="Move up">Up</button>
    <button class="ghost" disabled={picked === order.length - 1} onclick={() => move(1)} title="Move down">Down</button>
  </div>
  <ol role="listbox" tabindex="0" aria-label="Files" onkeydown={key}>
    {#each order as p, i (p)}
      <li role="option" aria-selected={i === picked} class:on={i === picked} onclick={() => (picked = i)} onkeydown={() => {}} title={p}>
        <span class="n mono">{String(i + 1).padStart(2, "0")}</span>{name(p)}
      </li>
    {/each}
  </ol>
  {#snippet footer()}
    <button class="ghost" onclick={() => ondone(null)}>Cancel</button>
    <span style="flex:1"></span>
    <button class="primary" onclick={() => ondone(order)}>Add {order.length} files</button>
  {/snippet}
</Dialog>

<style>
  .note {
    margin: 0 0 10px;
    color: var(--muted);
    font-size: 12px;
  }
  .tools {
    display: flex;
    gap: 4px;
    margin-bottom: 8px;
  }
  ol {
    list-style: none;
    margin: 0;
    padding: 4px;
    max-height: 320px;
    overflow-y: auto;
    background: var(--sunken);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    outline: none;
  }
  li {
    display: flex;
    gap: 10px;
    padding: 5px 8px;
    border-radius: var(--radius-s);
    cursor: default;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  li.on {
    background: var(--accent-soft);
  }
  .n {
    color: var(--faint);
  }
</style>
