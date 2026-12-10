<script lang="ts">
  import { onMount } from "svelte";
  import { api, type UpdateCheck } from "../lib/api";
  import { app } from "../lib/store.svelte";
  import Dialog from "./Dialog.svelte";

  let result = $state<UpdateCheck | null>(app.update);
  let failed = $state("");

  onMount(() => {
    app.update = null;
    if (result) return;
    api
      .checkUpdates()
      .then((r) => (result = r))
      .catch((e) => (failed = String(e)));
  });

  function openRelease() {
    if (result) api.openRelease(result.url).catch((e) => app.notify("error", String(e)));
    app.dialog = null;
  }
</script>

<Dialog title="Check for updates" onclose={() => (app.dialog = null)}>
  {#if failed}
    <p>The check could not run: {failed}</p>
  {:else if !result}
    <p class="muted">Asking GitHub for the latest release…</p>
  {:else if result.problem}
    <p>{result.problem}</p>
    <p class="muted">This is Wyvern DDP {result.current}.</p>
  {:else if result.newer}
    <p>Version {result.latest} is available. This is version {result.current}.</p>
  {:else}
    <p>You're up to date. Wyvern DDP {result.current} is the latest version.</p>
  {/if}
  {#snippet footer()}
    {#if result?.newer}
      <button class="ghost" onclick={() => (app.dialog = null)}>Not now</button>
      <button class="primary" onclick={openRelease}>Open the release page</button>
    {:else}
      <button class="primary" onclick={() => (app.dialog = null)}>Done</button>
    {/if}
  {/snippet}
</Dialog>

<style>
  p {
    margin: 0 0 8px;
  }
  .muted {
    color: var(--muted);
  }
</style>
