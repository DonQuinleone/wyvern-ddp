<script lang="ts">
  import { orderColumns } from "../lib/store.svelte";
  import { msf } from "../lib/time";
  import { CDTEXT_LANGUAGES, khz, PROJECT_RATES, type Charset, type ProjectSettings } from "../lib/types";

  type Key = keyof ProjectSettings;
  let {
    section,
    value,
    set,
    columns,
    defaults = false,
  }: {
    section: "disc" | "spacing" | "ddp" | "columns";
    value: ProjectSettings;
    set: <K extends Key>(key: K, v: ProjectSettings[K]) => void;
    columns: Record<string, boolean>;
    /** The fields are the defaults for new projects, which include their CD-Text language. */
    defaults?: boolean;
  } = $props();

  const num = (e: Event) => Math.max(0, Math.round(Number((e.currentTarget as HTMLInputElement).value) || 0));
  const frames = (k: Key) => (e: Event) => set(k, num(e) as never);
  const ordered = $derived(orderColumns(value.column_order));

  function shift(i: number, by: -1 | 1) {
    const keys = ordered.map((c) => c.key);
    [keys[i], keys[i + by]] = [keys[i + by], keys[i]];
    set("column_order", keys);
  }
</script>

{#if section === "disc"}
  <label class="row">Sample rate
    <select value={value.sample_rate} onchange={(e) => set("sample_rate", Number(e.currentTarget.value))}>
      {#each PROJECT_RATES as r (r)}<option value={r}>{khz(r)}{r === 44100 ? " (CD)" : ""}</option>{/each}
    </select>
  </label>
  <p class="note">Playback and audio exports run at this rate. The DDP image is always written at 44.1 kHz and 16 bits, resampled and dithered when the project runs higher.</p>
  <label class="row">Maximum disc length
    <span class="pair">
      <input type="number" min="1" max="99" value={value.max_minutes} onchange={frames("max_minutes")} /> min
      <input type="number" min="0" max="59" value={value.max_seconds} onchange={frames("max_seconds")} /> s
    </span>
  </label>
  <p class="note">Discs longer than {msf((value.max_minutes * 60 + value.max_seconds) * 75).slice(0, 5)} are flagged. Most pressing plants accept up to 79:48; the Red Book limit is 79:57:74.</p>
  {#if defaults}
    <label class="row">CD-Text language
      <select value={value.cdtext_language ?? 9} onchange={(e) => set("cdtext_language", Number(e.currentTarget.value))}>
        {#each CDTEXT_LANGUAGES as l (l.code)}<option value={l.code}>{l.name}</option>{/each}
      </select>
    </label>
    <label class="row">Character set
      <select value={value.cdtext_charset ?? "latin1"} onchange={(e) => set("cdtext_charset", e.currentTarget.value as Charset)}>
        <option value="latin1">Latin-1</option>
        <option value="ms-jis">Japanese (MS-JIS)</option>
      </select>
    </label>
  {/if}
{:else if section === "spacing"}
  <p class="note">How added audio files are laid out on the disc. Times are in CD frames; 75 frames make a second.</p>
  <label class="row">Pause between tracks <span class="pair"><input type="number" value={value.pause_frames} onchange={frames("pause_frames")} /> frames ({msf(value.pause_frames)})</span></label>
  <label class="row">First track marker before the audio <span class="pair"><input type="number" value={value.before_first_track} onchange={frames("before_first_track")} /> frames</span></label>
  <label class="row">Track markers before the audio <span class="pair"><input type="number" value={value.before_track} onchange={frames("before_track")} /> frames</span></label>
  <label class="row">Track end after the audio <span class="pair"><input type="number" value={value.after_track} onchange={frames("after_track")} /> frames</span></label>
  <label class="row">Disc end after the last audio <span class="pair"><input type="number" value={value.after_last_track} onchange={frames("after_last_track")} /> frames</span></label>
  <label class="check"><input type="checkbox" checked={value.new_lane_per_file} onchange={(e) => set("new_lane_per_file", e.currentTarget.checked)} /> Put each file on its own lane</label>
{:else if section === "ddp"}
  <label class="row">Checksum file name <input value={value.checksum_file} onchange={(e) => set("checksum_file", e.currentTarget.value.trim() || "CHECKSUM.MD5")} /></label>
  <label class="check"><input type="checkbox" checked={value.upc_on_every_entry} onchange={(e) => set("upc_on_every_entry", e.currentTarget.checked)} /> Repeat the UPC/EAN on every PQ entry</label>
  <label class="check"><input type="checkbox" checked={value.ddp_dither} onchange={(e) => set("ddp_dither", e.currentTarget.checked)} /> Dither the 16-bit render of the DDP (TPDF)</label>
  <p class="note">Off, samples are rounded to 16 bits without dither. Untouched 16-bit audio is copied unchanged either way.</p>
  <label class="row">PQ sheet notes <textarea rows="3" value={value.pq_notes} onchange={(e) => set("pq_notes", e.currentTarget.value)} placeholder="Printed under the header"></textarea></label>
  <label class="row">PQ sheet file name <input value={value.pq_sheet_name} onchange={(e) => set("pq_sheet_name", e.currentTarget.value.trim() || "{folder} PQ sheet")} /></label>
  <p class="note">{"{folder}"} is the DDP folder's name; {"{album}"} and {"{project}"} work too. The PDF goes beside the DDP folder.</p>
{:else}
  <p class="note">Columns shown in the track table, in order. You can also right-click the table header.</p>
  <div class="cols">
    {#each ordered as c, i (c.key)}
      <label class="check">
        <input type="checkbox" checked={columns[c.key]} disabled={c.key === "title"} onchange={(e) => set("columns", { ...value.columns, [c.key]: e.currentTarget.checked })} />
        {c.label}
      </label>
      <span class="move">
        <button class="ghost" title="Move earlier" aria-label="Move {c.label} earlier" disabled={i === 0} onclick={() => shift(i, -1)}>↑</button>
        <button class="ghost" title="Move later" aria-label="Move {c.label} later" disabled={i === ordered.length - 1} onclick={() => shift(i, 1)}>↓</button>
      </span>
    {/each}
  </div>
{/if}

<style>
  .cols {
    display: grid;
    grid-template-columns: 1fr auto;
    align-items: center;
    gap: 2px 12px;
  }
  .move button {
    min-height: 22px;
    height: 22px;
    padding: 0 7px;
  }
</style>
