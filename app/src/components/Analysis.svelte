<script lang="ts">
  import { api } from "../lib/api";
  import { app } from "../lib/store.svelte";
  import { fmtDb, msf, SPF, RATE } from "../lib/time";
  import type { Pause, PauseOptions, PeakReport } from "../lib/types";
  import Dialog from "./Dialog.svelte";

  let { mode }: { mode: string } = $props();
  const doc = $derived(app.doc!);
  let busy = $state(false);

  // Normalise.
  let target = $state(-0.3);
  let useTrue = $state(true);
  /** Each clip on its own, or one shift for all, measured from the files or from the clips as they now play. */
  let relation = $state<"each" | "files" | "clips">("each");
  const ids = $derived(doc.selection.kind === "clips" && doc.selection.ids.length ? doc.selection.ids : doc.project.clips.map((c) => c.id));

  async function normalise() {
    busy = true;
    try {
      const snap = doc.snapshot;
      const peaks: Record<number, number> = {};
      for (const id of ids) {
        const c = snap.clips.find((c) => c.id === id)!;
        const [sp, tp] = await api.regionPeak(snap, c.source, c.offset, c.length);
        peaks[id] = useTrue ? tp : sp;
      }
      const gains = Object.fromEntries(ids.map((id) => [id, snap.clips.find((c) => c.id === id)!.gain_db]));
      const together = ids.length > 1 && relation !== "each";
      const playing = (id: number) => peaks[id] + (relation === "clips" ? gains[id] : 0);
      const loudest = Math.max(...ids.map(playing));
      if (!isFinite(loudest)) {
        app.notify("error", "The selected clips are silent.");
        return;
      }
      const gain = (id: number) => {
        if (!together) return target - peaks[id];
        return (relation === "clips" ? gains[id] : 0) + target - loudest;
      };
      doc.edit("Normalise", (p) => {
        for (const id of ids) {
          if (isFinite(peaks[id])) p.clips.find((c) => c.id === id)!.gain_db = Math.round(gain(id) * 100) / 100;
        }
      });
      app.notify("ok", `Normalised ${ids.length} ${ids.length === 1 ? "clip" : "clips"} to ${target} ${useTrue ? "dBTP" : "dBFS"}.`);
      app.dialog = null;
    } catch (e) {
      app.notify("error", String(e));
    } finally {
      busy = false;
    }
  }

  // Find peaks.
  let peaks = $state<PeakReport | null>(null);
  async function scan() {
    busy = true;
    try {
      peaks = await api.findPeaks(doc.snapshot);
    } catch (e) {
      app.notify("error", String(e));
    } finally {
      busy = false;
    }
  }

  // Pause detection.
  const savedPauses = JSON.parse(localStorage.getItem("pause-detection") ?? "{}");
  let threshold = $state<number>(savedPauses.threshold ?? -60);
  let minSeconds = $state<number>(savedPauses.minSeconds ?? 1.5);
  let minTrack = $state<number>(savedPauses.minTrack ?? 30);
  let keepLonger = $state<number>(savedPauses.keepLonger ?? 5);
  let pregapMarkers = $state<boolean>(savedPauses.pregapMarkers ?? true);
  let keepMetadata = $state<boolean>(savedPauses.keepMetadata ?? true);
  let replace = $state(false);
  let pauses = $state<Pause[] | null>(null);
  let kept = $state<number[]>([]);
  const multi = $derived(doc.discCount > 1);
  const pauseOptions = $derived<PauseOptions>({
    min_track: Math.round(minTrack * RATE),
    keep_longer_than: Math.round(keepLonger * RATE),
    pregap_markers: pregapMarkers,
    replace: replace && !multi,
    keep_metadata: keepMetadata,
  });

  $effect(() => {
    localStorage.setItem("pause-detection", JSON.stringify({ threshold, minSeconds, minTrack, keepLonger, pregapMarkers, keepMetadata }));
  });

  $effect(() => {
    const found = pauses;
    const options = pauseOptions;
    if (!found) return;
    api
      .selectPauses(doc.snapshot, $state.snapshot(found), options)
      .then((k) => (kept = k))
      .catch((e) => app.notify("error", String(e)));
  });

  async function detect() {
    busy = true;
    try {
      pauses = await api.detectPauses(doc.snapshot, threshold, Math.round(minSeconds * RATE));
    } catch (e) {
      app.notify("error", String(e));
    } finally {
      busy = false;
    }
  }

  async function markPauses() {
    if (!pauses) return;
    try {
      const before = doc.project.tracks.length;
      const p = await api.applyPauses(doc.snapshot, $state.snapshot(pauses), pauseOptions);
      doc.replace(pauseOptions.replace ? "Replace tracks from pauses" : "Tracks from pauses", p);
      const n = p.tracks.length - (pauseOptions.replace ? 0 : before);
      app.notify("ok", pauseOptions.replace ? `The disc now has ${n} ${n === 1 ? "track" : "tracks"}.` : `Added ${n} ${n === 1 ? "track" : "tracks"}.`);
      app.dialog = null;
    } catch (e) {
      app.notify("error", String(e));
    }
  }

  $effect(() => {
    if (mode === "peaks" && !peaks && !busy) scan();
  });

  const titles: Record<string, string> = { normalize: "Normalise clips", peaks: "Peaks", pauses: "Find pauses", clip: "Clip" };
</script>

<Dialog title={titles[mode]} onclose={() => (app.dialog = null)}>
  {#if mode === "normalize" || mode === "clip"}
    <p class="note">Sets clip gain so the loudest point of {ids.length === doc.project.clips.length ? "every clip" : `the ${ids.length} selected ${ids.length === 1 ? "clip" : "clips"}`} reaches the target.</p>
    <label class="row">Target <span class="pair"><input type="number" step="0.1" max="0" bind:value={target} /> {useTrue ? "dBTP" : "dBFS"}</span></label>
    <label class="check"><input type="checkbox" bind:checked={useTrue} /> Measure true peak (oversampled) rather than sample peak</label>
    <div class="choices" role="radiogroup" aria-label="Levels">
      <label class="check"><input type="radio" bind:group={relation} value="each" /> Each clip on its own</label>
      <label class="check"><input type="radio" bind:group={relation} value="files" disabled={ids.length < 2} /> Together, relative to the files' original levels</label>
      <label class="check"><input type="radio" bind:group={relation} value="clips" disabled={ids.length < 2} /> Together, relative to the clips' current levels</label>
    </div>
    {#if relation === "files" && ids.length > 1}
      <p class="hint">Every clip gets the same gain, set by the loudest file. Gain differences between the clips are lost.</p>
    {:else if relation === "clips" && ids.length > 1}
      <p class="hint">Every clip's gain moves by the same amount, so the loudest clip at its current gain reaches the target and the differences between clips stay.</p>
    {/if}
  {:else if mode === "peaks"}
    {#if busy}<p class="note">Scanning the whole disc…</p>
    {:else if peaks}
      <p class="sum">Sample peak <b class="mono">{fmtDb(peaks.sample_peak_db, 2)} dBFS</b>, true peak <b class="mono" class:hot={peaks.true_peak_db > -1}>{fmtDb(peaks.true_peak_db, 2)} dBTP</b></p>
      <ol>
        {#each peaks.hits as h, i (i)}
          <li><button class="ghost" onclick={() => app.seek(h.position)}><span class="mono">{msf(Math.floor(h.position / SPF))}{#if h.to - h.from > RATE * 1.5}<small class="held">for {Math.round((h.to - h.from) / RATE)} s</small>{/if}</span><span class="mono">{fmtDb(h.sample_db, 2)} dBFS</span><span class="mono" class:hot={h.true_db > -1}>{fmtDb(h.true_db, 2)} dBTP</span></button></li>
        {/each}
      </ol>
    {/if}
  {:else if mode === "pauses"}
    <p class="note">Finds quiet stretches in the mix, for splitting a continuous recording into tracks.</p>
    <label class="row">Quieter than <span class="pair"><input type="number" step="1" max="0" bind:value={threshold} onchange={() => (pauses = null)} /> dBFS</span></label>
    <label class="row">For at least <span class="pair"><input type="number" step="0.1" min="0.1" bind:value={minSeconds} onchange={() => (pauses = null)} /> seconds</span></label>
    <label class="row">Shortest track <span class="pair"><input type="number" step="1" min="0" bind:value={minTrack} /> seconds</span></label>
    <label class="row">Always split after <span class="pair"><input type="number" step="0.5" min="0" bind:value={keepLonger} /> seconds of pause</span></label>
    <p class="hint">A pause that would leave a track shorter than the shortest track is ignored, unless the pause itself is longer than the second time.</p>
    <label class="check"><input type="checkbox" bind:checked={pregapMarkers} /> Make each pause the next track's pause (index 00), with the track starting where the audio returns</label>
    <label class="row">Tracks
      <select bind:value={replace} disabled={multi}>
        <option value={false}>Add a track at each pause</option>
        <option value={true}>Replace the track list</option>
      </select>
    </label>
    {#if multi}
      <p class="hint">A project with several CDs can only have tracks added.</p>
    {:else if replace}
      <label class="check"><input type="checkbox" bind:checked={keepMetadata} /> Keep the tracks' CD-Text, ISRCs and flags, in track order</label>
      <p class="hint">Every track marker and index is replaced. The disc's own details, such as its UPC/EAN, stay as they are.</p>
    {/if}
    {#if pauses}
      <p class="sum">{pauses.length} {pauses.length === 1 ? "pause" : "pauses"} found, {kept.length} {kept.length === 1 ? "starts a track" : "start tracks"}.</p>
      <ol>
        {#each pauses as p, i (i)}
          <li class:ignored={!kept.includes(i)}><button class="ghost" onclick={() => app.seek(p.end)}><span class="mono">{msf(Math.floor(p.start / SPF))}</span><span class="mono">to {msf(Math.floor(p.end / SPF))}</span><span class="mono">{((p.end - p.start) / RATE).toFixed(1)} s</span><span>{kept.includes(i) ? "" : "Ignored"}</span></button></li>
        {/each}
      </ol>
    {/if}
  {/if}
  {#snippet footer()}
    <button class="ghost" onclick={() => (app.dialog = null)}>Close</button>
    {#if mode === "normalize" || mode === "clip"}
      <button class="primary" disabled={busy || !ids.length} onclick={normalise}>{busy ? "Measuring…" : "Normalise"}</button>
    {:else if mode === "peaks"}
      <button class="primary" disabled={busy} onclick={scan}>Scan again</button>
    {:else}
      <button disabled={busy} onclick={detect}>{busy ? "Listening…" : "Find pauses"}</button>
      <button class="primary" disabled={!kept.length || !pauses} onclick={markPauses}>{pauseOptions.replace ? "Replace the track list" : "Add tracks"}</button>
    {/if}
  {/snippet}
</Dialog>

<style>
  .held {
    margin-left: 8px;
    color: var(--faint);
    font-family: var(--sans, inherit);
  }
  .note {
    color: var(--muted);
    margin: 0 0 12px;
  }
  .row {
    display: grid;
    grid-template-columns: 140px 1fr;
    align-items: center;
    gap: 12px;
    margin-bottom: 8px;
  }
  .pair {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .pair input {
    width: 80px;
  }
  .check {
    display: flex;
    gap: 8px;
    align-items: center;
    color: var(--text);
    margin-bottom: 6px;
  }
  .choices {
    margin-top: 10px;
  }
  .sum b {
    font-weight: 500;
  }
  .hot {
    color: var(--error);
  }
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
    max-height: 280px;
    overflow: auto;
  }
  .hint {
    color: var(--faint);
    font-size: 12px;
    margin: -2px 0 8px;
  }
  .ignored {
    opacity: 0.5;
  }
  ol button {
    display: grid;
    grid-template-columns: 1.5fr 1fr 1fr 1fr;
    width: 100%;
    text-align: left;
  }
</style>
