<script lang="ts">
  import { ask, open } from "@tauri-apps/plugin-dialog";
  import { api } from "../lib/api";
  import { exportsApi } from "../lib/exports";
  import { app } from "../lib/store.svelte";
  import { msf } from "../lib/time";
  import type { Verification } from "../lib/types";
  import Dialog from "./Dialog.svelte";

  let { onreport }: { onreport: (r: { title: string; result: Verification; dir: string }) => void } = $props();
  const doc = $derived(app.doc!);
  const s = $derived(app.settings);
  const errors = $derived(doc.issues.filter((i) => i.severity === "error"));
  const warnings = $derived(doc.issues.filter((i) => i.severity === "warning"));
  const safe = (n: string) => n.replace(/[\\/:*?"<>|]+/g, "-").trim();
  let parent = $state(localStorage.getItem("ddp-parent") ?? "");
  let name = $state(safe(`${app.doc!.project.album.text.title || app.doc!.name} DDP`));
  let busy = $state(false);
  const dir = $derived(parent ? `${parent.replace(/\/$/, "")}/${name}` : "");

  async function choose() {
    const d = await open({ directory: true, title: "Where should the DDP folder go?" });
    if (d) {
      parent = d as string;
      localStorage.setItem("ddp-parent", parent);
    }
  }

  async function write() {
    if (!dir) return;
    let overwrite = false;
    if ((await api.pathExists(dir)) && !(await api.dirIsEmpty(dir))) {
      overwrite = await ask(`${name} already holds a DDP image. Replace its files?`, { title: "Replace DDP image", kind: "warning", okLabel: "Replace" });
      if (!overwrite) return;
    }
    busy = true;
    try {
      const result = await api.writeDdp(doc.snapshot, {
        dir,
        checksumFile: doc.project.settings.checksum_file,
        upcOnEveryEntry: doc.project.settings.upc_on_every_entry,
        overwrite,
      });
      if (s.pqSheetAfterWrite) {
        await exportsApi.pqSheet(doc.snapshot, `${parent}/${name} PQ sheet.pdf`, s).catch((e) => app.notify("error", `PQ sheet: ${e}`));
      }
      if (s.zipAfterWrite) {
        await exportsApi.zip(dir, `${dir}.zip`).catch((e) => app.notify("error", `ZIP: ${e}`));
      }
      app.dialog = null;
      if (s.verifyAfterWrite || !result.ok) onreport({ title: "DDP image written", result, dir });
      else app.notify("ok", `Wrote ${name}.`);
    } catch (e) {
      app.notify("error", `Writing the DDP image failed: ${e}`);
    } finally {
      busy = false;
    }
  }
</script>

<Dialog title="Write DDP image" onclose={() => (app.dialog = null)}>
  <p class="sum">{doc.project.tracks.length} tracks, {msf(doc.project.end)}{doc.project.album.upc ? `, UPC/EAN ${doc.project.album.upc}` : ", no UPC/EAN"}. DDP 2.00 with PQ, CD-Text and an MD5 checksum file.</p>
  <label class="row">Folder name <input bind:value={name} /></label>
  <div class="row">Save in
    <span class="pick"><span class="path" title={parent}>{parent ? (parent.length > 44 ? `…${parent.slice(-43)}` : parent) : "Not chosen"}</span><button onclick={choose}>Choose…</button></span>
  </div>
  <label class="check"><input type="checkbox" bind:checked={s.pqSheetAfterWrite} onchange={() => app.saveSettings()} /> Save a PQ sheet PDF beside it</label>
  <label class="check"><input type="checkbox" bind:checked={s.zipAfterWrite} onchange={() => app.saveSettings()} /> Pack it into a ZIP file for upload</label>
  <label class="check"><input type="checkbox" bind:checked={s.verifyAfterWrite} onchange={() => app.saveSettings()} /> Read it back and verify the checksums</label>
  {#if errors.length}
    <div class="block">
      <strong>Fix {errors.length === 1 ? "this problem" : `these ${errors.length} problems`} first</strong>
      <ul>{#each errors as e, i (i)}<li>{e.track == null ? "Disc" : `Track ${e.track + 1}`}: {e.message}</li>{/each}</ul>
    </div>
  {:else if warnings.length}
    <div class="warn">
      <strong>{warnings.length} {warnings.length === 1 ? "warning" : "warnings"}</strong>
      <ul>{#each warnings as e, i (i)}<li>{e.track == null ? "Disc" : `Track ${e.track + 1}`}: {e.message}</li>{/each}</ul>
    </div>
  {/if}
  {#snippet footer()}
    <button class="ghost" onclick={() => (app.dialog = null)}>Cancel</button>
    <button class="primary" disabled={busy || !dir || !name.trim() || errors.length > 0} onclick={write}>{busy ? "Writing…" : "Write DDP image"}</button>
  {/snippet}
</Dialog>

<style>
  .sum {
    color: var(--muted);
    margin: 0 0 14px;
  }
  .row {
    display: grid;
    grid-template-columns: 110px 1fr;
    align-items: center;
    gap: 12px;
    margin-bottom: 10px;
  }
  .pick {
    display: flex;
    gap: 8px;
    align-items: center;
    min-width: 0;
  }
  .path {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--text);
  }
  .check {
    display: flex;
    gap: 8px;
    align-items: center;
    color: var(--text);
    margin-bottom: 6px;
  }
  .block,
  .warn {
    margin-top: 12px;
    padding: 10px 12px;
    border-radius: 8px;
    font-size: 12px;
  }
  .block {
    background: color-mix(in srgb, var(--error) 12%, transparent);
    color: var(--error);
  }
  .warn {
    background: color-mix(in srgb, var(--warn) 12%, transparent);
    color: var(--warn);
  }
  ul {
    margin: 6px 0 0;
    padding-left: 18px;
    color: var(--text);
  }
</style>
