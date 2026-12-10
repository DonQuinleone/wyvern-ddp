<script lang="ts">
  import { ask, open } from "@tauri-apps/plugin-dialog";
  import { onMount } from "svelte";
  import { api } from "../lib/api";
  import { app, COLUMNS, KEY_ACTIONS, keyName } from "../lib/store.svelte";
  import { msf } from "../lib/time";
  import Dialog from "./Dialog.svelte";

  let tab = $state("general");
  let devices = $state<string[]>([]);
  const s = $derived(app.settings);
  const TABS = [
    ["general", "General"],
    ["import", "Adding audio"],
    ["playback", "Playback"],
    ["ddp", "DDP and PQ sheet"],
    ["table", "Track table"],
    ["keys", "Shortcuts"],
  ];

  let capturing = $state<string | null>(null);

  // Captures the next key press for an action; Escape cancels, and a key already in use moves to this action.
  function capture(e: KeyboardEvent) {
    if (!capturing) return;
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Escape" || ["Shift", "Alt", "Meta", "Control"].includes(e.key)) {
      if (e.key === "Escape") capturing = null;
      return;
    }
    const key = e.key.length === 1 ? e.key.toLowerCase() : e.key;
    for (const [id, k] of Object.entries(s.keys)) if (k === key && id !== capturing) s.keys[id] = "";
    s.keys[capturing] = key;
    capturing = null;
    save();
  }

  function resetKeys() {
    s.keys = Object.fromEntries(KEY_ACTIONS.map((a) => [a.id, a.key]));
    save();
  }

  onMount(async () => {
    devices = await api.devices().catch(() => []);
  });

  const save = () => app.saveSettings();
  const num = (e: Event) => Math.max(0, Math.round(Number((e.currentTarget as HTMLInputElement).value) || 0));

  async function reset() {
    if (await ask("Put every setting back to its default?", { title: "Reset settings", kind: "warning", okLabel: "Reset" })) app.resetSettings();
  }

  async function logo() {
    const f = await open({ filters: [{ name: "Pictures", extensions: ["png", "jpg", "jpeg"] }] });
    if (f) {
      s.pqLogo = f as string;
      save();
    }
  }
</script>

<svelte:window onkeydowncapture={capture} />

<Dialog title="Settings" wide onclose={() => (app.dialog = null)}>
  <div class="layout">
    <nav>
      {#each TABS as [k, l] (k)}
        <button class="ghost" class:on={tab === k} onclick={() => (tab = k)}>{l}</button>
      {/each}
    </nav>
    <div class="pane">
      {#if tab === "general"}
        <label class="row">Appearance
          <select bind:value={s.theme} onchange={save}>
            <option value="dark">Dark</option>
            <option value="light">Light</option>
            <option value="system">Match the system</option>
          </select>
        </label>
        <label class="row">Maximum disc length
          <span class="pair">
            <input type="number" min="1" max="99" bind:value={s.maxMinutes} onchange={save} /> min
            <input type="number" min="0" max="59" bind:value={s.maxSeconds} onchange={save} /> s
          </span>
        </label>
        <p class="note">Discs longer than {msf((s.maxMinutes * 60 + s.maxSeconds) * 75).slice(0, 5)} are flagged. Most pressing plants accept up to 79:48; the Red Book limit is 79:57:74.</p>
        <label class="row">Time display
          <select bind:value={s.timeDisplay} onchange={save}>
            <option value="msf">CD time (minutes:seconds:frames)</option>
            <option value="clock">Clock time (h:mm:ss.ms)</option>
          </select>
        </label>
        <h4>Editing</h4>
        <label class="check"><input type="checkbox" bind:checked={s.snapToFrames} onchange={save} /> Snap edits to CD frames (1/75 s)</label>
        <label class="check"><input type="checkbox" bind:checked={s.snapToEdges} onchange={save} /> Snap to clip edges, markers and the playhead</label>
        <label class="check"><input type="checkbox" bind:checked={s.ripple} onchange={save} /> Moving or trimming a clip moves the clips after it</label>
        <h4>Projects</h4>
        <label class="check"><input type="checkbox" bind:checked={s.reopen} onchange={save} /> Reopen the projects that were open when Wyvern last closed</label>
      {:else if tab === "import"}
        <p class="note">How new audio files are laid out on the disc. Times are in CD frames; 75 frames make a second.</p>
        <label class="row">Pause between tracks <span class="pair"><input type="number" value={s.import.pause_frames} onchange={(e) => { s.import.pause_frames = num(e); save(); }} /> frames ({msf(s.import.pause_frames)})</span></label>
        <label class="row">First track marker before the audio <span class="pair"><input type="number" value={s.import.before_first_track} onchange={(e) => { s.import.before_first_track = num(e); save(); }} /> frames</span></label>
        <label class="row">Track markers before the audio <span class="pair"><input type="number" value={s.import.before_track} onchange={(e) => { s.import.before_track = num(e); save(); }} /> frames</span></label>
        <label class="row">Track end after the audio <span class="pair"><input type="number" value={s.import.after_track} onchange={(e) => { s.import.after_track = num(e); save(); }} /> frames</span></label>
        <label class="row">Disc end after the last audio <span class="pair"><input type="number" value={s.import.after_last_track} onchange={(e) => { s.import.after_last_track = num(e); save(); }} /> frames</span></label>
        <h4>Titles</h4>
        <label class="check"><input type="checkbox" bind:checked={s.import.titles_from_filenames} onchange={save} /> Use file names as track titles</label>
        <label class="check"><input type="checkbox" bind:checked={s.import.remove_leading_numbers} onchange={save} disabled={!s.import.titles_from_filenames} /> Remove leading track numbers</label>
        <label class="check"><input type="checkbox" bind:checked={s.import.underscores_to_spaces} onchange={save} disabled={!s.import.titles_from_filenames} /> Turn underscores into spaces</label>
        <label class="check"><input type="checkbox" bind:checked={s.import.title_case} onchange={save} disabled={!s.import.titles_from_filenames} /> Capitalise each word</label>
        <h4>Files</h4>
        <label class="row">Mono files play
          <select bind:value={s.import.mono} onchange={save}>
            <option value="both">On both sides</option>
            <option value="left">Left only</option>
            <option value="right">Right only</option>
          </select>
        </label>
        <label class="check"><input type="checkbox" bind:checked={s.import.new_lane_per_file} onchange={save} /> Put each file on its own lane</label>
      {:else if tab === "playback"}
        <label class="row">Output device
          <select value={s.device ?? ""} onchange={(e) => { s.device = e.currentTarget.value || null; api.setDevice(s.device); save(); }}>
            <option value="">System default</option>
            {#each devices as d (d)}<option value={d}>{d}</option>{/each}
          </select>
        </label>
        <label class="row">Transition preview <span class="pair">
          <input type="number" min="1" max="30" bind:value={s.transitionPre} onchange={save} /> s before,
          <input type="number" min="1" max="30" bind:value={s.transitionPost} onchange={save} /> s after</span>
        </label>
        <label class="check"><input type="checkbox" bind:checked={s.followPlayhead} onchange={save} /> Scroll the timeline to follow playback</label>
      {:else if tab === "ddp"}
        <label class="row">Checksum file name <input bind:value={s.checksumFile} onchange={save} /></label>
        <label class="check"><input type="checkbox" bind:checked={s.upcOnEveryEntry} onchange={save} /> Repeat the UPC/EAN on every PQ entry</label>
        <label class="check"><input type="checkbox" bind:checked={s.verifyAfterWrite} onchange={save} /> Verify the image after writing it</label>
        <label class="check"><input type="checkbox" bind:checked={s.pqSheetAfterWrite} onchange={save} /> Save a PQ sheet PDF beside the image</label>
        <label class="check"><input type="checkbox" bind:checked={s.zipAfterWrite} onchange={save} /> Also pack the image into a ZIP file</label>
        <h4>PQ sheet</h4>
        <label class="row">Prepared by <input bind:value={s.createdBy} onchange={save} placeholder="Studio or engineer" /></label>
        <label class="row">Notes <textarea rows="3" bind:value={s.pqText} onchange={save} placeholder="Printed under the header"></textarea></label>
        <div class="row">Logo
          <span class="pair">
            {#if s.pqLogo}<span class="path" title={s.pqLogo}>{s.pqLogo.split(/[\\/]/).pop()}</span><button class="ghost" onclick={() => { s.pqLogo = null; save(); }}>Remove</button>
            {:else}<button onclick={logo}>Choose…</button>{/if}
          </span>
        </div>
        <label class="row">Logo height <span class="pair"><input type="number" min="5" max="40" bind:value={s.pqLogoHeight} onchange={save} /> mm</span></label>
      {:else if tab === "table"}
        <p class="note">Columns shown in the track table. You can also right-click the table header.</p>
        {#each COLUMNS as c (c.key)}
          <label class="check"><input type="checkbox" bind:checked={s.columns[c.key]} disabled={c.key === "title"} onchange={save} /> {c.label}</label>
        {/each}
      {:else if tab === "keys"}
        <p class="note">Click a shortcut, then press the key to use. Shortcuts with ⌘ are set in the menus. Single keys never fire while you are typing in a field.</p>
        <div class="keys">
          {#each KEY_ACTIONS as a (a.id)}
            <span>{a.label}</span>
            <button class="key" class:capturing={capturing === a.id} onclick={() => (capturing = capturing === a.id ? null : a.id)}>
              {capturing === a.id ? "Press a key…" : s.keys[a.id] ? keyName(s.keys[a.id]) : "None"}
            </button>
          {/each}
        </div>
        <button class="ghost" onclick={resetKeys}>Restore default shortcuts</button>
      {/if}
    </div>
  </div>
  {#snippet footer()}
    <button class="ghost" onclick={reset}>Reset to defaults</button>
    <span style="flex:1"></span>
    <button class="primary" onclick={() => (app.dialog = null)}>Done</button>
  {/snippet}
</Dialog>

<style>
  .keys {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 6px 16px;
    align-items: center;
    margin-bottom: 12px;
    font-size: 12.5px;
  }
  .key {
    min-width: 110px;
    font-family: var(--mono);
    font-size: 12px;
  }
  .key.capturing {
    border-color: var(--accent);
    color: var(--accent);
  }
  .layout {
    display: grid;
    grid-template-columns: 170px 1fr;
    gap: 20px;
    min-height: 380px;
  }
  nav {
    display: flex;
    flex-direction: column;
    gap: 2px;
    border-right: 1px solid var(--line);
    padding-right: 12px;
  }
  nav button {
    text-align: left;
    color: var(--muted);
  }
  nav button.on {
    background: var(--accent-soft);
    color: var(--text);
    border-color: transparent;
  }
  .pane {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .row {
    display: grid;
    grid-template-columns: 220px 1fr;
    align-items: center;
    gap: 12px;
  }
  .pair {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--muted);
  }
  .pair input {
    width: 70px;
  }
  .check {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--text);
  }
  h4 {
    margin: 8px 0 0;
    font-size: 13px;
    font-weight: 600;
  }
  .note {
    margin: 0;
    color: var(--muted);
    font-size: 12px;
  }
  .path {
    color: var(--text);
    max-width: 220px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
