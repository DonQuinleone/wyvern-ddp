<script lang="ts">
  import { app, type Choice } from "../lib/store.svelte";
  import Dialog from "./Dialog.svelte";

  let { choice }: { choice: Choice } = $props();
  let checked = $state(false);
</script>

<Dialog title={choice.title} onclose={() => app.answer(null)}>
  {#each choice.message as line, i (i)}<p>{line}</p>{/each}
  {#if choice.list?.length}
    <ul>
      {#each choice.list as item, i (i)}<li>{item}</li>{/each}
    </ul>
  {/if}
  {#if choice.check}
    <label class="check"><input type="checkbox" bind:checked /> {choice.check}</label>
  {/if}
  {#snippet footer()}
    <button class="ghost" onclick={() => app.answer(null)}>Cancel</button>
    <span style="flex:1"></span>
    {#each choice.choices as c (c.id)}
      <button class:primary={c.primary} onclick={() => app.answer({ id: c.id, checked })}>{c.label}</button>
    {/each}
  {/snippet}
</Dialog>

<style>
  p {
    margin: 0 0 8px;
  }
  ul {
    max-height: 180px;
    overflow: auto;
    margin: 0 0 10px;
    padding: 6px 10px 6px 26px;
    border-radius: 6px;
    background: var(--sunken);
    font-size: 12.5px;
  }
  .check {
    display: flex;
    gap: 8px;
    align-items: center;
    margin-top: 6px;
  }
</style>
