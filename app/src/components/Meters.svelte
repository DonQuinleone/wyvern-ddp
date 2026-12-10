<script lang="ts">
  import { untrack } from "svelte";
  import { api } from "../lib/api";
  import { app } from "../lib/store.svelte";
  import { db, fmtDb } from "../lib/time";

  let gonio = $state<HTMLCanvasElement>();
  const m = $derived(app.meters);
  const show = $derived(app.settings.meters);
  let hold = $state([-Infinity, -Infinity]);
  let holdAt = [0, 0];
  let maxSample = $state(-Infinity);

  const FLOOR = -48;
  const toPct = (v: number) => `${Math.max(0, Math.min(1, (v - FLOOR) / -FLOOR)) * 100}%`;
  // EBU R128 scales run from -2 to +1 times their range around the -23 LUFS target.
  const TARGET = -23;
  const lufsPct = (v: number) => {
    const r = show.ebuScale;
    return `${Math.max(0, Math.min(1, (v - TARGET + 2 * r) / (3 * r))) * 100}%`;
  };

  $effect(() => {
    if (!m) return;
    untrack(() => update(m));
  });

  function update(m: NonNullable<typeof app.meters>) {
    const now = performance.now();
    const next = [...hold];
    for (let ch = 0; ch < 2; ch++) {
      const v = db(m.true_peak[ch]);
      if (v >= next[ch] || now - holdAt[ch] > show.holdSeconds * 1000) {
        next[ch] = v;
        holdAt[ch] = now;
      }
      if (m.playing) maxSample = Math.max(maxSample, db(m.peak[ch]));
    }
    hold = next;
    drawScope();
  }

  function drawScope() {
    const m = app.meters;
    if (!gonio || !m) return;
    const dpr = window.devicePixelRatio || 1;
    if (gonio.width !== 120 * dpr) {
      gonio.width = 120 * dpr;
      gonio.height = 120 * dpr;
    }
    const g = gonio.getContext("2d")!;
    const s = gonio.width;
    g.globalCompositeOperation = "source-over";
    g.fillStyle = getComputedStyle(gonio).getPropertyValue("--sunken");
    g.globalAlpha = 0.35;
    g.fillRect(0, 0, s, s);
    g.globalAlpha = 1;
    g.strokeStyle = getComputedStyle(gonio).getPropertyValue("--line");
    g.beginPath();
    g.moveTo(s / 2, 0);
    g.lineTo(s / 2, s);
    g.moveTo(0, s / 2);
    g.lineTo(s, s / 2);
    g.stroke();
    g.fillStyle = getComputedStyle(gonio).getPropertyValue("--accent");
    for (let i = 0; i + 1 < m.scope.length; i += 2) {
      const x = s / 2 + m.scope[i] * s * 0.48;
      const y = s / 2 - m.scope[i + 1] * s * 0.48;
      g.fillRect(x, y, 2, 2);
    }
  }

  const reset = () => {
    hold = [-Infinity, -Infinity];
    maxSample = -Infinity;
    api.resetMeters();
  };
</script>

<section class="meters" aria-label="Meters">
  {#if show.peak}
    <div class="peaks">
      {#each [0, 1] as ch (ch)}
        <div class="ch">
          <span class="lab">{ch ? "R" : "L"}</span>
          <div class="track">
            <div class="fill" style:width={toPct(m ? db(m.peak[ch]) : -Infinity)}></div>
            {#if show.hold}<div class="hold" class:clip={hold[ch] > -0.1} style:left={toPct(hold[ch])}></div>{/if}
          </div>
        </div>
      {/each}
      <div class="scale mono">
        {#each [-48, -36, -24, -12, -6, -3, 0] as v (v)}<span style:left={toPct(v)}>{v}</span>{/each}
      </div>
    </div>
  {/if}

  {#if show.ebu}
    <div class="loud" title="EBU +{show.ebuScale} scale; the mark is the -23 LUFS target">
      <div class="row"><span>Momentary</span><div class="lbar"><div style:width={lufsPct(m?.momentary ?? -200)}></div><i style:left={lufsPct(TARGET)}></i></div><b class="mono">{fmtDb(m?.momentary ?? -200)}</b></div>
      <div class="row"><span>Short term</span><div class="lbar"><div style:width={lufsPct(m?.short_term ?? -200)}></div><i style:left={lufsPct(TARGET)}></i></div><b class="mono">{fmtDb(m?.short_term ?? -200)}</b></div>
    </div>
  {/if}

  <div class="bottom">
    {#if show.gonio}<canvas bind:this={gonio} class="gonio" title="Goniometer"></canvas>{/if}
    <dl>
      {#if show.ebu}<dt>Integrated</dt><dd class="mono">{fmtDb(m?.integrated ?? -200)} <small>LUFS</small></dd>{/if}
      {#if show.lra}<dt>Range</dt><dd class="mono">{(m?.range ?? 0).toFixed(1)} <small>LU</small></dd>{/if}
      <dt>True peak</dt><dd class="mono" class:hot={(m ? db(m.max_true_peak) : -200) > -1}>{fmtDb(m ? db(m.max_true_peak) : -200)} <small>dBTP</small></dd>
      <dt>Sample peak</dt><dd class="mono">{fmtDb(maxSample)} <small>dBFS</small></dd>
      {#if show.correlation}<dt>Correlation</dt><dd class="mono" class:hot={(m?.correlation ?? 0) < 0}>{(m?.correlation ?? 0).toFixed(2)}</dd>{/if}
    </dl>
  </div>
  <button class="ghost reset" onclick={reset}>Reset meters</button>
</section>

<style>
  .meters {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 12px;
  }
  .ch {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-bottom: 4px;
  }
  .lab {
    width: 10px;
    font-size: 11px;
    color: var(--faint);
  }
  .track {
    position: relative;
    flex: 1;
    height: 8px;
    border-radius: 4px;
    background: var(--sunken);
    overflow: hidden;
  }
  .fill {
    position: absolute;
    inset: 0 auto 0 0;
    background: linear-gradient(90deg, var(--ok) 0 70%, var(--warn) 85%, var(--error) 97%);
    background-size: 100vw 100%;
    border-radius: 4px;
  }
  .hold {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 2px;
    background: var(--text);
  }
  .hold.clip {
    background: var(--error);
    width: 4px;
  }
  .scale {
    position: relative;
    height: 12px;
    margin-left: 16px;
    font-size: 9px;
    color: var(--faint);
  }
  .scale span {
    position: absolute;
    transform: translateX(-50%);
  }
  .loud .row {
    display: grid;
    grid-template-columns: 74px 1fr 44px;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    color: var(--muted);
    margin-bottom: 4px;
  }
  .lbar {
    position: relative;
    height: 6px;
    background: var(--sunken);
    border-radius: 3px;
    overflow: hidden;
  }
  .lbar div {
    height: 100%;
    background: var(--accent);
  }
  .lbar i {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 1px;
    background: var(--text);
    opacity: 0.5;
  }
  .row b {
    text-align: right;
    font-weight: 500;
    color: var(--text);
  }
  .bottom {
    display: flex;
    gap: 12px;
    align-items: flex-start;
  }
  .gonio {
    width: 120px;
    height: 120px;
    border-radius: var(--radius);
    background: var(--sunken);
    border: 1px solid var(--line);
    flex: none;
  }
  dl {
    margin: 0;
    display: grid;
    grid-template-columns: auto auto;
    gap: 4px 10px;
    font-size: 12px;
    align-content: start;
  }
  dt {
    color: var(--muted);
  }
  dd {
    margin: 0;
    text-align: right;
  }
  dd small {
    color: var(--faint);
    font-size: 10px;
  }
  .hot {
    color: var(--error);
  }
  .reset {
    align-self: flex-start;
    font-size: 12px;
    color: var(--muted);
    padding: 2px 6px;
  }
</style>
