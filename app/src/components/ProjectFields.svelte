<script lang="ts">
  import { COLUMNS } from "../lib/store.svelte";
  import { msf } from "../lib/time";
  import { khz, PROJECT_RATES, type ProjectSettings } from "../lib/types";

  type Key = keyof ProjectSettings;
  let {
    section,
    value,
    set,
    columns,
  }: {
    section: "disc" | "spacing" | "ddp" | "columns";
    value: ProjectSettings;
    set: <K extends Key>(key: K, v: ProjectSettings[K]) => void;
    columns: Record<string, boolean>;
  } = $props();

  const num = (e: Event) => Math.max(0, Math.round(Number((e.currentTarget as HTMLInputElement).value) || 0));
  const frames = (k: Key) => (e: Event) => set(k, num(e) as never);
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
  <label class="row">PQ sheet notes <textarea rows="3" value={value.pq_notes} onchange={(e) => set("pq_notes", e.currentTarget.value)} placeholder="Printed under the header"></textarea></label>
{:else}
  <p class="note">Columns shown in the track table. You can also right-click the table header.</p>
  {#each COLUMNS as c (c.key)}
    <label class="check">
      <input type="checkbox" checked={columns[c.key]} disabled={c.key === "title"} onchange={(e) => set("columns", { ...value.columns, [c.key]: e.currentTarget.checked })} />
      {c.label}
    </label>
  {/each}
{/if}
