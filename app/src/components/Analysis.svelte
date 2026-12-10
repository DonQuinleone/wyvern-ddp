<script lang="ts">
  import { api } from "../lib/api";
  import { app } from "../lib/store.svelte";
  import { fmtDb, msf, SPF, RATE } from "../lib/time";
  import type { Pause, PeakReport } from "../lib/types";
  import Dialog from "./Dialog.svelte";

  let { mode, onaddtrack }: { mode: string; onaddtrack: (frame: number) => void } = $props();
  const doc = $derived(app.doc!);
  let busy = $state(false);

  // Normalise.
  let target = $state(-0.3);
  let useTrue = $state(true);
  let together = $state(false);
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
      const loudest = Math.max(...Object.values(peaks));
      if (!isFinite(loudest)) {
        app.notify("error", "The selected clips are silent.");
        return;
      }
      doc.edit("Normalise", (p) => {
        for (const id of ids) {
          const peak = together ? loudest : peaks[id];
          if (isFinite(peak)) p.clips.find((c) => c.id === id)!.gain_db = Math.round((target - peak) * 100) / 100;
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
  let threshold = $state(-60);
  let minSeconds = $state(1.5);
  let pauses = $state<Pause[] | null>(null);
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

  function markPauses() {
    if (!pauses) return;
    const before = app.doc!.project.settings.before_track;
    for (const p of pauses) {
      if (p.start === 0) continue;
      onaddtrack(Math.max(0, Math.floor(p.end / SPF) - before));
    }
    app.dialog = null;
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
    <label class="check"><input type="checkbox" bind:checked={together} disabled={ids.length < 2} /> Keep the clips' levels relative to each other</label>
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
    <label class="row">Quieter than <span class="pair"><input type="number" step="1" max="0" bind:value={threshold} /> dBFS</span></label>
    <label class="row">For at least <span class="pair"><input type="number" step="0.1" min="0.1" bind:value={minSeconds} /> seconds</span></label>
    {#if pauses}
      <p class="sum">{pauses.length} {pauses.length === 1 ? "pause" : "pauses"} found.</p>
      <ol>
        {#each pauses as p, i (i)}
          <li><button class="ghost" onclick={() => app.seek(p.end)}><span class="mono">{msf(Math.floor(p.start / SPF))}</span><span class="mono">to {msf(Math.floor(p.end / SPF))}</span><span class="mono">{((p.end - p.start) / RATE).toFixed(1)} s</span></button></li>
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
      <button class="primary" disabled={!pauses?.length} onclick={markPauses}>Add a track after each pause</button>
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
  ol button {
    display: grid;
    grid-template-columns: 1.5fr 1fr 1fr;
    width: 100%;
    text-align: left;
  }
</style>
