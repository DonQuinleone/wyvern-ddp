<script lang="ts">
  import { open, save } from "@tauri-apps/plugin-dialog";
  import { revealItemInDir } from "@tauri-apps/plugin-opener";
  import { onDestroy, onMount } from "svelte";
  import { exportsApi, defaultAudioExport, exportRate, isLossy, pqSheetName, type AudioExportOptions } from "../lib/exports";
  import { app, importOptions } from "../lib/store.svelte";
  import { khz, PROJECT_RATES } from "../lib/types";
  import Dialog from "./Dialog.svelte";

  let { mode, onopened }: { mode: string; onopened: () => void } = $props();
  const doc = $derived(app.doc!);
  const saved = localStorage.getItem("audio-export");
  let opts = $state<AudioExportOptions>({ ...defaultAudioExport(), ...(saved ? JSON.parse(saved) : {}) });
  let preview = $state("");
  let busy = $state(false);
  const MP3_BITRATES = [64, 96, 112, 128, 160, 192, 224, 256, 320];
  const lossy = $derived(isLossy(opts.format));
  const projectRate = $derived(doc.project.settings.sample_rate);
  const rates = $derived(lossy ? [44100, 48000] : PROJECT_RATES);
  const discModes = ["export-disc", "export-cue", "export-pq"];
  let disc = $state(0);
  const cd = $derived(Math.min(disc, doc.discCount - 1));
  const base = $derived(
    (doc.project.album.text.title || doc.name).replace(/[\\/:*?"<>|]+/g, "-") + (doc.discCount > 1 && discModes.includes(mode) ? ` CD${cd + 1}` : ""),
  );

  const titles: Record<string, string> = {
    "export-tracks": "Export tracks",
    "export-disc": "Export the disc as one file",
    "export-cue": "Export cue sheet and audio",
    "export-pq": "Export PQ sheet",
    "export-csv": "Export track list",
    backup: "Back up project with audio",
    "import-cue": "Open cue sheet",
    markers: "Tracks from markers in files",
  };
  const audioModes = ["export-tracks", "export-disc", "export-cue"];

  /** The options as sent: the project rate filled in. */
  const only = app.exportOnly;
  onDestroy(() => (app.exportOnly = null));

  function resolved(): AudioExportOptions {
    const o = $state.snapshot(opts) as AudioExportOptions;
    return { ...o, sample_rate: exportRate(o, projectRate), only: only ?? [], project_name: doc.name };
  }

  $effect(() => {
    localStorage.setItem("audio-export", JSON.stringify(opts));
    if (mode === "export-tracks" && doc.project.tracks.length)
      exportsApi.filename(doc.snapshot, only?.[0] ?? 0, resolved()).then((n) => (preview = n)).catch(() => (preview = ""));
  });

  $effect(() => {
    // A cue sheet describes one burnable file, so it is never lossy.
    if (mode === "export-cue" && lossy) opts.format = "wav";
    if (opts.sample_rate && !rates.includes(opts.sample_rate)) opts.sample_rate = 0;
    if (opts.format === "flac" && opts.bit_depth === 32) opts.bit_depth = 24;
    if (opts.bit_depth === 32) opts.dither = false;
  });

  onMount(() => {
    if (mode === "import-cue") importCue();
  });

  function done(msg: string, path?: string) {
    app.dialog = null;
    app.notify("ok", msg);
    if (path) revealItemInDir(path).catch(() => {});
  }

  async function run() {
    busy = true;
    const p = doc.snapshot;
    const o = resolved();
    const ext = o.format === "aiff" ? "aif" : o.format;
    try {
      if (mode === "export-tracks") {
        const dir = await open({ directory: true, title: "Export the tracks into" });
        if (!dir) return;
        const files = await exportsApi.tracks(p, dir as string, o);
        done(files.length === 1 ? "Exported 1 track." : `Exported ${files.length} tracks.`, files[0]);
      } else if (mode === "export-disc") {
        const path = await save({ defaultPath: `${base}.${ext}`, filters: [{ name: "Audio", extensions: [ext] }] });
        if (!path) return;
        await exportsApi.disc(p, cd, path, o);
        done("Exported the disc as one file.", path);
      } else if (mode === "export-cue") {
        const path = await save({ defaultPath: `${base}.cue`, filters: [{ name: "Cue sheet", extensions: ["cue"] }] });
        if (!path) return;
        await exportsApi.cue(p, cd, path, o);
        done("Exported the cue sheet and its audio.", path);
      } else if (mode === "export-pq") {
        // {folder} is the name Write DDP suggests for this CD's folder.
        const title = doc.discAlbum(cd).text.title;
        const folder = `${(doc.project.album.text.title || doc.name).replace(/[\\/:*?"<>|]+/g, "-").trim()} DDP${doc.discCount > 1 ? ` CD${cd + 1}` : ""}`;
        const name = pqSheetName(doc.project.settings.pq_sheet_name, { folder, album: title, project: doc.name });
        const path = await save({ defaultPath: name, filters: [{ name: "PDF", extensions: ["pdf"] }] });
        if (!path) return;
        await exportsApi.pqSheet(p, cd, path, app.settings);
        done("Saved the PQ sheet.", path);
      } else if (mode === "export-csv") {
        const path = await save({ defaultPath: `${base}.csv`, filters: [{ name: "CSV", extensions: ["csv"] }] });
        if (!path) return;
        await exportsApi.csv(p, path);
        done("Saved the track list.", path);
      } else if (mode === "backup") {
        const parent = await open({ directory: true, title: "Put the backup folder in" });
        if (!parent) return;
        const dir = `${parent}/${base} backup`;
        const project = await exportsApi.backup(p, base, dir);
        done("Backed up the project and its audio.", project);
      } else if (mode === "markers") {
        tracksFromMarkers();
      }
    } catch (e) {
      app.notify("error", String(e));
    } finally {
      busy = false;
    }
  }

  async function importCue() {
    const path = await open({ filters: [{ name: "Cue sheet", extensions: ["cue"] }] });
    if (!path) {
      app.dialog = null;
      return;
    }
    busy = true;
    try {
      const p = await exportsApi.importCue(path as string, importOptions(app.settings.projectDefaults));
      app.dialog = null;
      app.newDoc(p);
      app.doc!.markUnsaved();
      onopened();
      app.notify("ok", "Opened the cue sheet as a new project.");
    } catch (e) {
      app.notify("error", `Could not open the cue sheet: ${e}`);
      app.dialog = null;
    } finally {
      busy = false;
    }
  }

  async function tracksFromMarkers() {
    const frames: number[] = [];
    for (const c of doc.project.clips) {
      const s = doc.project.sources.find((s) => s.id === c.source)!;
      if (!/\.(wav|wave|aif|aiff|aifc)$/i.test(s.path)) continue;
      const marks = await exportsApi.fileMarkers(s.path).catch(() => []);
      for (const [at] of marks) {
        const pos = Math.round((at * 44100) / s.info.sample_rate);
        if (pos < c.offset || pos >= c.offset + c.length) continue;
        frames.push(Math.round((c.position + pos - c.offset) / 588));
      }
    }
    const fresh = frames.filter((f) => !doc.project.tracks.some((t) => Math.abs(t.start - f) < 75));
    if (!fresh.length) {
      app.notify("info", "None of the WAV or AIFF files in this project hold markers.");
      app.dialog = null;
      return;
    }
    doc.edit("Tracks from markers", (p) => {
      for (const f of fresh) {
        p.tracks.push({ id: p.next_id++, pregap: null, start: f, indexes: [], text: { title: "", performer: "", songwriter: "", composer: "", arranger: "", message: "" }, isrc: "", copy_permitted: false, pre_emphasis: false });
      }
      p.tracks.sort((a, b) => a.start - b.start);
      p.tracks[0].pregap = 0;
    });
    done(`Added ${fresh.length} ${fresh.length === 1 ? "track" : "tracks"} from file markers.`);
  }

  const action: Record<string, string> = {
    "export-tracks": "Choose folder and export",
    "export-disc": "Export",
    "export-cue": "Export",
    "export-pq": "Save PQ sheet",
    "export-csv": "Save CSV",
    backup: "Choose where and back up",
    markers: "Add tracks",
  };
</script>

{#if mode !== "import-cue"}
  <Dialog title={only && mode === "export-tracks" ? (only.length === 1 ? `Export track ${doc.trackNo(only[0])}` : `Export ${only.length} tracks`) : titles[mode]} onclose={() => (app.dialog = null)}>
    {#if doc.discCount > 1 && discModes.includes(mode)}
      <label class="row">CD
        <select bind:value={disc}>
          {#each Array.from({ length: doc.discCount }, (_, k) => k) as k (k)}<option value={k}>CD {k + 1}</option>{/each}
        </select>
      </label>
    {/if}
    {#if audioModes.includes(mode)}
      <div class="grid">
        <label>Format
          <select bind:value={opts.format}>
            <option value="wav">WAV</option>
            <option value="aiff">AIFF</option>
            <option value="flac">FLAC</option>
            {#if mode !== "export-cue"}
              <option value="mp3">MP3</option>
              <option value="ogg">Ogg Vorbis</option>
            {/if}
          </select>
        </label>
        <label>Sample rate
          <select bind:value={opts.sample_rate}>
            <option value={0}>Project rate ({khz(exportRate({ ...opts, sample_rate: 0 }, projectRate))})</option>
            {#each rates as r (r)}<option value={r}>{khz(r)}</option>{/each}
          </select>
        </label>
        {#if opts.format === "mp3"}
          <label>Bitrate
            <select bind:value={opts.mp3_vbr}>
              <option value={true}>Variable (VBR)</option>
              <option value={false}>Constant (CBR)</option>
            </select>
          </label>
        {:else if opts.format === "ogg"}
          <label>Quality
            <select value={Math.round(opts.ogg_quality * 10)} onchange={(e) => (opts.ogg_quality = Number(e.currentTarget.value) / 10)}>
              {#each [-1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10] as q (q)}<option value={q}>{q}{q === 6 ? " (default)" : ""}</option>{/each}
            </select>
          </label>
        {:else}
          <label>Bit depth
            <select bind:value={opts.bit_depth}>
              <option value={16}>16-bit</option>
              <option value={24}>24-bit</option>
              {#if opts.format !== "flac"}<option value={32}>32-bit float</option>{/if}
            </select>
          </label>
        {/if}
      </div>
      {#if opts.format === "flac"}
        <div class="grid">
          <label>Compression level
            <select bind:value={opts.flac_level}>
              {#each [0, 1, 2, 3, 4, 5, 6, 7, 8] as l (l)}<option value={l}>{l}{l === 0 ? " (fastest)" : l === 5 ? " (default)" : l === 8 ? " (smallest)" : ""}</option>{/each}
            </select>
          </label>
        </div>
      {/if}
      {#if opts.format === "mp3"}
        <div class="grid">
          {#if opts.mp3_vbr}
            <label>VBR quality
              <select bind:value={opts.mp3_quality}>
                {#each [0, 1, 2, 3, 4, 5, 6, 7, 8, 9] as q (q)}<option value={q}>V{q}{q === 0 ? " (best)" : ""}</option>{/each}
              </select>
            </label>
          {:else}
            <label>Constant bitrate
              <select bind:value={opts.mp3_bitrate}>
                {#each MP3_BITRATES as b (b)}<option value={b}>{b} kbit/s</option>{/each}
              </select>
            </label>
          {/if}
        </div>
      {/if}
      {#if lossy}
        <p class="hint">MP3 and Ogg Vorbis files are made at 44.1 or 48 kHz from the project mix, resampled when the project runs at another rate.</p>
      {:else}
        <label class="check"><input type="checkbox" bind:checked={opts.dither} disabled={opts.bit_depth === 32} /> Dither when reducing word length (TPDF)</label>
      {/if}
      {#if mode === "export-tracks"}
        <label class="check"><input type="checkbox" bind:checked={opts.include_own_pregap} /> Include each track's own pause at its start</label>
        <label class="check"><input type="checkbox" bind:checked={opts.include_next_pregap} /> Include the next track's pause at its end</label>
        <label class="row">File names <input class="mono" bind:value={opts.filename_template} /></label>
        <p class="hint">
          Use {"{track}"}, {"{track:02}"}, {"{disc}"}, {"{disc_track}"}, {"{project}"}, {"{title}"}, {"{performer}"}, {"{album}"}, {"{album_performer}"}, {"{isrc}"}, {"{upc}"}, {"{rate}"}, {"{bits}"}.{#if doc.discCount > 1}
            {"{track}"} counts from 1 on each CD, so add {"{disc}"} to keep the names apart, or use {"{disc_track}"} to count over the whole project.{/if}{#if preview}{" "}Track {only ? doc.trackNo(only[0]) : 1} becomes <b>{preview}</b>.{/if}
        </p>
        <label class="check"><input type="checkbox" bind:checked={opts.subfolder_from_album} /> Put the files in a folder named after the album</label>
      {/if}
      <h4>Tags</h4>
      <div class="tags">
        {#if opts.format === "flac" || opts.format === "ogg"}
          <label class="check"><input type="checkbox" bind:checked={opts.write_vorbis_comments} /> Vorbis comments</label>
        {:else}
          {#if opts.format === "wav"}
            <label class="check"><input type="checkbox" bind:checked={opts.write_riff_info} /> RIFF INFO</label>
            <label class="check"><input type="checkbox" bind:checked={opts.write_bwf} /> Broadcast WAV with ISRC</label>
          {/if}
          <label class="check"><input type="checkbox" bind:checked={opts.write_id3} /> ID3</label>
        {/if}
        <label class="check"><input type="checkbox" bind:checked={opts.include_cover} disabled={!doc.project.album.cover} /> Cover picture</label>
      </div>
    {:else if mode === "export-pq"}
      <p class="note">A printable A4 summary of every track and index with times, ISRCs and the UPC/EAN, for the pressing plant. Logo, notes and the "prepared by" line come from Settings.</p>
    {:else if mode === "export-csv"}
      <p class="note">One row per marker with CD times, codes and every CD-Text field, for spreadsheets and metadata systems.</p>
    {:else if mode === "backup"}
      <p class="note">Copies the project and every original audio file into a new folder, so the whole disc can be moved or archived.</p>
    {:else if mode === "markers"}
      <p class="note">Reads the markers stored in the project's WAV and AIFF files and places a track at each one.</p>
    {/if}
    {#snippet footer()}
      <button class="ghost" onclick={() => (app.dialog = null)}>Cancel</button>
      <button class="primary" disabled={busy || !doc.project.tracks.length && mode !== "markers"} onclick={run}>{busy ? "Working…" : action[mode]}</button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 10px;
    margin-bottom: 10px;
  }
  .grid label {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 12px;
  }
  .check {
    display: flex;
    gap: 8px;
    align-items: center;
    color: var(--text);
    margin-bottom: 6px;
  }
  .row {
    display: grid;
    grid-template-columns: 90px 1fr;
    align-items: center;
    gap: 10px;
    margin-top: 6px;
  }
  .hint,
  .note {
    color: var(--muted);
    font-size: 12px;
    margin: 6px 0 8px;
  }
  .hint b {
    color: var(--text);
    font-weight: 500;
  }
  h4 {
    margin: 10px 0 6px;
    font-size: 13px;
  }
  .tags {
    display: flex;
    flex-wrap: wrap;
    gap: 0 16px;
  }
</style>
