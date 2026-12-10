<script lang="ts">
  import { app } from "../lib/store.svelte";
  import { msf, SPF } from "../lib/time";
  import { trackColor } from "../lib/colors";

  const doc = $derived(app.doc);
  const max = $derived(doc ? doc.maxFrames : 1);
  // The strip always shows at least an 80-minute disc so capacity reads at a glance.
  const scale = $derived(doc ? Math.max(80 * 60 * 75, doc.project.end, max) : 1);
  const pct = (f: number) => `${(f / scale) * 100}%`;
  const total = $derived(doc ? doc.project.end : 0);
  const over = $derived(total > max);

  function seek(e: MouseEvent) {
    if (!doc) return;
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const f = ((e.clientX - r.left) / r.width) * scale;
    app.seek(Math.max(0, Math.min(f, total)) * SPF);
    doc.view.start = Math.max(0, f * SPF - doc.view.spp * 200);
  }
</script>

{#if doc}
  <section class="strip" aria-label="Disc overview">
    <button class="bar" onclick={seek} title="Click to jump there">
      {#each doc.project.tracks as t, i (t.id)}
        {@const a = t.pregap ?? t.start}
        <span class="pause" style:left={pct(a)} style:width={pct(t.start - a)}></span>
        <span
          class="seg"
          class:sel={doc.rows.includes(i)}
          style:left={pct(t.start)}
          style:width={pct(doc.trackEnd(i) - t.start)}
          style:background={trackColor(i, 0.9)}
        ></span>
      {/each}
      <span class="limit" style:left={pct(max)} title="Maximum length {msf(max)}"></span>
      <span class="mark" style:left={pct(74 * 60 * 75)}>74</span>
      <span class="mark" style:left={pct(80 * 60 * 75)}>80</span>
      <span class="head" style:left={pct(doc.playhead / SPF)}></span>
    </button>
    <div class="facts">
      <span class:over><b class="mono">{msf(total)}</b> of {msf(max).slice(0, 5)}</span>
      <span><b>{doc.project.tracks.length}</b> {doc.project.tracks.length === 1 ? "track" : "tracks"}</span>
    </div>
  </section>
{/if}

<style>
  .strip {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 8px 12px;
    background: var(--panel);
    border-bottom: 1px solid var(--line);
  }
  .bar {
    position: relative;
    flex: 1;
    height: 16px;
    min-height: 16px;
    padding: 0;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--sunken);
    overflow: hidden;
  }
  .seg,
  .pause {
    position: absolute;
    top: 2px;
    bottom: 2px;
  }
  .seg {
    border-radius: 2px;
    box-shadow: inset -1px 0 0 var(--sunken);
  }
  .seg.sel {
    top: 0;
    bottom: 0;
    box-shadow: inset 0 0 0 1.5px var(--text);
  }
  .pause {
    background: repeating-linear-gradient(135deg, var(--line-strong) 0 2px, transparent 2px 5px);
  }
  .limit {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 2px;
    background: var(--error);
  }
  .mark {
    position: absolute;
    top: 0;
    bottom: 0;
    border-left: 1px dashed var(--faint);
    font-size: 9px;
    line-height: 14px;
    padding-left: 3px;
    color: var(--faint);
  }
  .head {
    position: absolute;
    top: -1px;
    bottom: -1px;
    width: 2px;
    background: var(--playhead);
  }
  .facts {
    display: flex;
    gap: 14px;
    color: var(--muted);
    font-size: 12px;
    white-space: nowrap;
  }
  .facts b {
    color: var(--text);
    font-weight: 500;
  }
  .over,
  .over b {
    color: var(--error);
  }
</style>
