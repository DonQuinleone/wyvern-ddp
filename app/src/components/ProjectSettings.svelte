<script lang="ts">
  import { app } from "../lib/store.svelte";
  import type { ProjectSettings } from "../lib/types";
  import Dialog from "./Dialog.svelte";
  import ProjectFields from "./ProjectFields.svelte";

  const TABS = [
    ["disc", "Disc"],
    ["spacing", "Adding audio"],
    ["ddp", "DDP and PQ sheet"],
    ["columns", "Track table"],
  ] as const;
  let tab = $state<(typeof TABS)[number][0]>("disc");
  const doc = $derived(app.doc);

  function set<K extends keyof ProjectSettings>(key: K, v: ProjectSettings[K]) {
    if (!doc) return;
    // A new rate means converting the project's audio first.
    if (key === "sample_rate") app.setProjectRate(doc, v as number);
    else doc.edit("Project settings", (p) => (p.settings[key] = v));
  }

  async function useDefaults() {
    if (!doc || !(await app.setProjectRate(doc, app.settings.projectDefaults.sample_rate))) return;
    doc.edit("Project settings", (p) => (p.settings = structuredClone($state.snapshot(app.settings.projectDefaults))));
  }

  function makeDefaults() {
    if (!doc) return;
    const { language, charset } = doc.project.album;
    app.settings.projectDefaults = { ...structuredClone($state.snapshot(doc.project.settings)), cdtext_language: language, cdtext_charset: charset };
    app.saveSettings();
    app.notify("ok", "New projects will start with these settings.");
  }
</script>

{#if doc}
  <Dialog title="Project settings for {doc.name}" wide onclose={() => (app.dialog = null)}>
    <div class="settings-layout">
      <nav>
        {#each TABS as [k, l] (k)}
          <button class="ghost" class:on={tab === k} onclick={() => (tab = k)}>{l}</button>
        {/each}
      </nav>
      <div class="pane">
        <p class="note">Saved in this project file. Changes can be undone.</p>
        <ProjectFields section={tab} value={doc.project.settings} {set} columns={doc.columns} />
      </div>
    </div>
    {#snippet footer()}
      <button class="ghost" onclick={useDefaults}>Use app defaults</button>
      <button class="ghost" onclick={makeDefaults}>Make these the defaults</button>
      <span style="flex:1"></span>
      <button class="primary" onclick={() => (app.dialog = null)}>Done</button>
    {/snippet}
  </Dialog>
{/if}
