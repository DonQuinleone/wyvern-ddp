<script lang="ts">
  import { open } from "@tauri-apps/plugin-dialog";
  import { app } from "../lib/store.svelte";
  import { msf, parseMsf, SPF, RATE } from "../lib/time";
  import { trackColor } from "../lib/colors";
  import type { ChannelMap, FadeCurve, TextKey } from "../lib/types";
  import { TEXT_KEYS } from "../lib/types";
  import { PRESETS } from "../lib/fades";
  import CurveIcon from "./CurveIcon.svelte";

  const GENRES = [
    "Not used", "Not defined", "Adult contemporary", "Alternative rock", "Children's music", "Classical",
    "Contemporary Christian", "Country", "Dance", "Easy listening", "Erotic", "Folk", "Gospel", "Hip hop", "Jazz",
    "Latin", "Musical", "New age", "Opera", "Operetta", "Pop", "Rap", "Reggae", "Rock", "Rhythm and blues",
    "Sound effects", "Spoken word", "World music",
  ];
  const LABELS: Record<TextKey, string> = {
    title: "Title",
    performer: "Performer",
    songwriter: "Songwriter",
    composer: "Composer",
    arranger: "Arranger",
    message: "Message",
  };

  const doc = $derived(app.doc);
  const sel = $derived(doc?.selection ?? { kind: "none" as const });
  const clip = $derived(doc && sel.kind === "clips" && sel.ids.length === 1 ? doc.project.clips.find((c) => c.id === sel.ids[0]) : undefined);
  const source = $derived(clip && doc ? doc.project.sources.find((s) => s.id === clip.source) : undefined);
  const ti = $derived(sel.kind === "track" ? sel.index : -1);
  const track = $derived(doc && ti >= 0 ? doc.project.tracks[ti] : undefined);
  const pause = $derived(track ? track.start - (track.pregap ?? (ti === 0 ? 0 : track.start)) : 0);

  function setText(i: number | null, k: TextKey, v: string) {
    if (!doc) return;
    const cur = i == null ? doc.project.album.text[k] : doc.project.tracks[i].text[k];
    if (cur !== v) doc.edit(`Edit ${k}`, (p) => (i == null ? (p.album.text[k] = v) : (p.tracks[i].text[k] = v)));
  }

  function clipEdit(label: string, fn: (c: NonNullable<typeof clip>) => void) {
    if (!doc || !clip) return;
    const id = clip.id;
    doc.edit(label, (p) => fn(p.clips.find((c) => c.id === id)!));
  }

  const ms = (samples: number) => Math.round((samples / RATE) * 1000);

  async function chooseCover() {
    const f = await open({ filters: [{ name: "Pictures", extensions: ["jpg", "jpeg", "png"] }] });
    if (f && doc) doc.edit("Cover picture", (p) => (p.album.cover = f as string));
  }
</script>

<section class="inspector">
  {#if !doc}
    <p class="hint">No project open.</p>
  {:else if clip && source}
    <h3>Clip</h3>
    <label>Name <input value={clip.name} onblur={(e) => e.currentTarget.value !== clip.name && clipEdit("Rename clip", (c) => (c.name = e.currentTarget.value))} /></label>
    <div class="grid2">
      <label>Gain (dB)
        <input type="number" step="0.1" min="-60" max="24" value={clip.gain_db.toFixed(1)}
          onchange={(e) => clipEdit("Clip gain", (c) => (c.gain_db = Math.max(-60, Math.min(24, Number(e.currentTarget.value) || 0))))} />
      </label>
      <label class="check"><input type="checkbox" checked={clip.muted} onchange={() => clipEdit("Mute clip", (c) => (c.muted = !c.muted))} /> Muted</label>
    </div>
    {#each [["fade_in", "Fade in"], ["fade_out", "Fade out"]] as const as [k, l] (k)}
      <div class="grid2">
        <label>{l} (ms)
          <input type="number" min="0" step="10" value={ms(clip[k].length)}
            onchange={(e) => clipEdit(l, (c) => (c[k].length = Math.max(0, Math.min(c.length, Math.round((Number(e.currentTarget.value) / 1000) * RATE)))))} />
        </label>
        <label>Curve
          <span class="curve">
            <span class="preview" title="Curve shape"><CurveIcon fade={clip[k]} out={k === "fade_out"} /></span>
            <select value={clip[k].curve} onchange={(e) => clipEdit(`${l} curve`, (c) => (c[k].curve = e.currentTarget.value as FadeCurve))}>
              {#each PRESETS as c (c.curve)}<option value={c.curve}>{c.label}</option>{/each}
              {#if clip[k].curve === "custom" || clip[k].points?.length}<option value="custom">Custom</option>{/if}
            </select>
          </span>
        </label>
      </div>
    {/each}
    <div class="grid2">
      <button onclick={() => app.editFades(clip.id, "in")}>Edit fade in…</button>
      <button onclick={() => app.editFades(clip.id, "out")}>Edit fade out…</button>
    </div>
    <dl>
      <dt>Position</dt><dd class="mono">{msf(clip.position / SPF)}</dd>
      <dt>Length</dt><dd class="mono">{msf(clip.length / SPF)}</dd>
      <dt>File</dt><dd class="path" title={source.path}>{source.path.split(/[\\/]/).pop()}</dd>
      <dt>Format</dt><dd>{source.info.format.toUpperCase()}, {(source.info.sample_rate / 1000).toFixed(1)} kHz, {source.info.float ? "float" : `${source.info.bits}-bit`}, {source.info.channels === 1 ? "mono" : `${source.info.channels} ch`}</dd>
      {#if source.converted}<dt>Playback</dt><dd>Converted to {(doc.project.settings.sample_rate / 1000).toFixed(1)} kHz float</dd>{/if}
    </dl>
    {#if source.info.channels === 1 || source.channel_map !== "both"}
      <label>Mono source plays
        <select value={source.channel_map} onchange={(e) => doc.edit("Channel map", (p) => (p.sources.find((s) => s.id === source.id)!.channel_map = e.currentTarget.value as ChannelMap))}>
          <option value="both">On both sides</option>
          <option value="left">Left only</option>
          <option value="right">Right only</option>
        </select>
      </label>
    {/if}
  {:else if track}
    <h3><span class="sw" style:background={trackColor(ti)}></span>Track {ti + 1}</h3>
    {#each TEXT_KEYS as k (k)}
      <label>{LABELS[k]} <input value={track.text[k]} onblur={(e) => setText(ti, k, e.currentTarget.value)} /></label>
    {/each}
    <h4>Pause before the track</h4>
    <div class="pause">
      <input
        class="mono"
        value={msf(pause)}
        onblur={(e) => {
          const f = parseMsf(e.currentTarget.value);
          if (f == null) e.currentTarget.value = msf(pause);
          else if (f !== pause) doc.setPause(ti, f);
        }}
        onkeydown={(e) => e.key === "Enter" && e.currentTarget.blur()}
      />
      {#if ti > 0}
        <button onclick={() => doc.setPause(ti, 0)} disabled={pause === 0}>None</button>
        <button onclick={() => doc.setPause(ti, 150)}>2 s</button>
      {/if}
    </div>
    <p class="hint">
      {#if ti === 0}
        The first track must start at least 2 seconds (00:02:00) into the disc. This gap is its pause.
      {:else}
        Silence or audio played before the track's index 01, shown as index 00 on players. You can also drag the dashed marker before the track's flag on the timeline.
      {/if}
    </p>
    <h4>Flags</h4>
    <label class="check">
      <input type="checkbox" checked={track.copy_permitted} onchange={() => doc.edit("Copy flag", (p) => (p.tracks[ti].copy_permitted = !track.copy_permitted))} />
      Digital copy permitted
    </label>
    <label class="check">
      <input type="checkbox" checked={track.pre_emphasis} onchange={() => doc.edit("Emphasis flag", (p) => (p.tracks[ti].pre_emphasis = !track.pre_emphasis))} />
      Pre-emphasis (50/15 µs)
    </label>
    <p class="hint">Copy sets the DCP flag that tells players and rippers copying is allowed. Only set pre-emphasis if the audio was mastered with emphasis; players then apply de-emphasis.</p>
    <dl>
      <dt>Index 01</dt><dd class="mono">{msf(track.start)}</dd>
      <dt>Length</dt><dd class="mono">{msf(doc.trackEnd(ti) - track.start)}</dd>
      <dt>ISRC</dt><dd class="mono">{track.isrc || "none"}</dd>
    </dl>
  {:else}
    <h3>Disc</h3>
    {#each TEXT_KEYS as k (k)}
      <label>{LABELS[k]} <input value={doc.project.album.text[k]} onblur={(e) => setText(null, k, e.currentTarget.value)} /></label>
    {/each}
    <label>Genre
      <select value={doc.project.album.genre?.code ?? 0}
        onchange={(e) => {
          const code = Number(e.currentTarget.value);
          doc.edit("Genre", (p) => (p.album.genre = code ? { code, text: p.album.genre?.text ?? "" } : null));
        }}>
        {#each GENRES as g, i (i)}{#if i !== 1}<option value={i}>{i === 0 ? "None" : g}</option>{/if}{/each}
      </select>
    </label>
    {#if doc.project.album.genre}
      <label>Genre description <input value={doc.project.album.genre.text} onblur={(e) => doc.edit("Genre text", (p) => (p.album.genre!.text = e.currentTarget.value))} /></label>
    {/if}
    <label>Year <input value={doc.project.album.year} maxlength="4" inputmode="numeric" placeholder="Written into file tags only"
      onblur={(e) => e.currentTarget.value.trim() !== doc.project.album.year && doc.edit("Year", (p) => (p.album.year = e.currentTarget.value.trim()))} /></label>
    <label>Master ID <input value={doc.project.album.master_id} maxlength="48" placeholder="Written into the DDP identifier"
      onblur={(e) => e.currentTarget.value !== doc.project.album.master_id && doc.edit("Master ID", (p) => (p.album.master_id = e.currentTarget.value))} /></label>
    <div class="cover">
      <span>Cover picture</span>
      {#if doc.project.album.cover}
        <span class="path" title={doc.project.album.cover}>{doc.project.album.cover.split(/[\\/]/).pop()}</span>
        <button class="ghost" onclick={() => doc.edit("Remove cover", (p) => (p.album.cover = null))}>Remove</button>
      {:else}
        <button onclick={chooseCover}>Choose…</button>
      {/if}
    </div>
    <p class="hint">Select a track in the table or a clip on the timeline to edit it here.</p>
  {/if}
</section>

<style>
  h4 {
    margin: 14px 0 6px;
    font-size: 12px;
    font-weight: 600;
    color: var(--muted);
  }
  .pause {
    display: flex;
    gap: 6px;
  }
  .pause input {
    width: 96px;
  }
  .inspector {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px;
  }
  h3 {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 0 0 2px;
    font-size: 14px;
    font-weight: 600;
  }
  .sw {
    width: 10px;
    height: 10px;
    border-radius: 50%;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 3px;
    font-size: 12px;
  }
  label.check {
    flex-direction: row;
    align-items: center;
    gap: 6px;
    padding-top: 18px;
  }
  label input,
  label select {
    color: var(--text);
    font-size: 13px;
  }
  .curve {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .curve select {
    flex: 1;
    min-width: 0;
  }
  .preview {
    display: grid;
    place-items: center;
    width: 30px;
    height: 24px;
    border-radius: var(--radius-s);
    background: var(--sunken);
    color: var(--accent);
  }
  .grid2 {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 4px 10px;
    margin: 4px 0;
    font-size: 12px;
  }
  dt {
    color: var(--muted);
  }
  dd {
    margin: 0;
  }
  .path {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .cover {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    color: var(--muted);
  }
  .cover .path {
    color: var(--text);
    flex: 1;
  }
  .hint {
    color: var(--faint);
    font-size: 12px;
    margin: 4px 0 0;
  }
</style>
