<script lang="ts">
  import { ask, open } from "@tauri-apps/plugin-dialog";
  import { api } from "../lib/api";
  import { exportsApi, pqSheetName } from "../lib/exports";
  import { app } from "../lib/store.svelte";
  import { msf } from "../lib/time";
  import type { Verification } from "../lib/types";
  import Dialog from "./Dialog.svelte";

  let { onreport }: { onreport: (r: { title: string; result: Verification; dir: string }) => void } = $props();
  const doc = $derived(app.doc!);
  const s = $derived(app.settings);
  const count = $derived(doc.discCount);
  /** The CD to write, or -1 for every CD. */
  let only = $state(-1);
  const chosen = $derived(only >= 0 && only < count ? [only] : Array.from({ length: count }, (_, k) => k));
  const applies = (d: number | null) => d == null || chosen.includes(d);
  const errors = $derived(doc.issues.filter((i) => i.severity === "error" && applies(i.disc)));
  const warnings = $derived(doc.issues.filter((i) => i.severity === "warning" && applies(i.disc)));
  const safe = (n: string) => n.replace(/[\\/:*?"<>|]+/g, "-").trim();
  let parent = $state(localStorage.getItem("ddp-parent") ?? "");
  let name = $state(safe(`${app.doc!.project.album.text.title || app.doc!.name} DDP`));
  let busy = $state(false);
  const base = $derived(parent.replace(/\/$/, ""));
  const folder = (k: number) => (count > 1 ? `${name} CD${k + 1}` : name);
  const dir = $derived(parent ? `${base}/${folder(chosen[0])}` : "");
  const tracks = $derived(chosen.reduce((n, k) => n + doc.discTracks(k)[1] - doc.discTracks(k)[0], 0));
  const length = $derived(chosen.reduce((n, k) => n + doc.discEnd(k) - doc.discStart(k), 0));

  async function choose() {
    const d = await open({ directory: true, title: "Where should the DDP folder go?" });
    if (d) {
      parent = d as string;
      localStorage.setItem("ddp-parent", parent);
    }
  }

  async function write() {
    if (!dir) return;
    const full = new Set<string>();
    for (const k of chosen) {
      const d = `${base}/${folder(k)}`;
      if ((await api.pathExists(d)) && !(await api.dirIsEmpty(d))) full.add(d);
    }
    let overwrite = false;
    if (full.size) {
      const what = full.size === 1 ? `${[...full][0].split("/").pop()} already holds a DDP image` : `${full.size} of the folders already hold DDP images`;
      overwrite = await ask(`${what}. Replace their files?`, { title: "Replace DDP image", kind: "warning", okLabel: "Replace" });
      if (!overwrite) return;
    }
    busy = true;
    const project = doc.snapshot;
    const results: { k: number; dir: string; result: Verification }[] = [];
    try {
      for (const k of chosen) {
        const d = `${base}/${folder(k)}`;
        const result = await api.writeDdp(project, k, {
          dir: d,
          checksumFile: doc.project.settings.checksum_file,
          upcOnEveryEntry: doc.project.settings.upc_on_every_entry,
          overwrite,
        });
        results.push({ k, dir: d, result });
        if (s.pqSheetAfterWrite) {
          const pdf = pqSheetName(doc.project.settings.pq_sheet_name, { folder: folder(k), album: doc.discAlbum(k).text.title, project: doc.name });
          await exportsApi.pqSheet(project, k, `${base}/${pdf}`, s).catch((e) => app.notify("error", `PQ sheet: ${e}`));
        }
        if (s.zipAfterWrite) {
          await exportsApi.zip(d, `${d}.zip`).catch((e) => app.notify("error", `ZIP: ${e}`));
        }
      }
      app.dialog = null;
      app.ddpWritten(chosen[0]);
      const ok = results.every((r) => r.result.ok);
      const shown = results.length === 1 ? results[0].dir.split("/").pop() : `${results.length} DDP images`;
      if (s.verifyAfterWrite || !ok) onreport({ title: results.length === 1 ? "DDP image written" : "DDP images written", ...merge(results), dir: results.length === 1 ? results[0].dir : base });
      else app.notify("ok", `Wrote ${shown}.`);
    } catch (e) {
      app.notify("error", `Writing the DDP image failed: ${e}`);
      if (results.length) app.notify("info", `Already written: ${results.map((r) => r.dir.split("/").pop()).join(", ")}.`);
    } finally {
      busy = false;
    }
  }

  /** One report for several images, each CD's findings under its folder name. */
  function merge(results: { k: number; dir: string; result: Verification }[]): { result: Verification } {
    if (results.length === 1) return { result: results[0].result };
    return {
      result: {
        ok: results.every((r) => r.result.ok),
        project: null,
        findings: results.flatMap((r) => r.result.findings.map((f) => ({ ...f, message: `CD ${r.k + 1}: ${f.message}` }))),
      },
    };
  }
</script>

<Dialog title="Write DDP image" onclose={() => (app.dialog = null)}>
  {#if count > 1}
    <p class="sum">
      {count} CDs. Each is written as its own DDP 2.00 image with PQ, CD-Text and an MD5 checksum file, starting at 00:00:00. Selected: {tracks}
      {tracks === 1 ? "track" : "tracks"}, {msf(length)}.
    </p>
    <label class="row">Write
      <select bind:value={only}>
        <option value={-1}>All {count} CDs</option>
        {#each Array.from({ length: count }, (_, k) => k) as k (k)}
          {@const upc = doc.discAlbum(k).upc}
          <option value={k}>CD {k + 1}{upc ? `, UPC/EAN ${upc}` : ""}</option>
        {/each}
      </select>
    </label>
  {:else}
    <p class="sum">{doc.project.tracks.length} tracks, {msf(doc.project.end)}{doc.project.album.upc ? `, UPC/EAN ${doc.project.album.upc}` : ", no UPC/EAN"}. DDP 2.00 with PQ, CD-Text and an MD5 checksum file.</p>
  {/if}
  <label class="row">Folder name <input bind:value={name} /></label>
  {#if count > 1 && name.trim()}
    <p class="folders">{chosen.map(folder).join(", ")}</p>
  {/if}
  <div class="row">Save in
    <span class="pick"><span class="path" title={parent}>{parent ? (parent.length > 44 ? `…${parent.slice(-43)}` : parent) : "Not chosen"}</span><button onclick={choose}>Choose…</button></span>
  </div>
  <label class="check"><input type="checkbox" bind:checked={s.pqSheetAfterWrite} onchange={() => app.saveSettings()} /> Save a PQ sheet PDF beside it</label>
  <label class="check"><input type="checkbox" bind:checked={s.zipAfterWrite} onchange={() => app.saveSettings()} /> Pack it into a ZIP file for upload</label>
  <label class="check"><input type="checkbox" bind:checked={s.verifyAfterWrite} onchange={() => app.saveSettings()} /> Read it back and verify the checksums</label>
  {#if errors.length}
    <div class="block">
      <strong>Fix {errors.length === 1 ? "this problem" : `these ${errors.length} problems`} first</strong>
      <ul>{#each errors as e, i (i)}<li>{doc.issueWhere(e)}: {doc.issueText(e)}</li>{/each}</ul>
    </div>
  {:else if warnings.length}
    <div class="warn">
      <strong>{warnings.length} {warnings.length === 1 ? "warning" : "warnings"}</strong>
      <ul>{#each warnings as e, i (i)}<li>{doc.issueWhere(e)}: {doc.issueText(e)}</li>{/each}</ul>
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
  .folders {
    margin: -4px 0 10px 122px;
    color: var(--faint);
    font-size: 12px;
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
