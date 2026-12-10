<script lang="ts">
  import { ask, open } from "@tauri-apps/plugin-dialog";
  import { onMount } from "svelte";
  import { api } from "../lib/api";
  import { app, defaultColumns, KEY_ACTIONS, keyName } from "../lib/store.svelte";
  import type { ProjectSettings } from "../lib/types";
  import Dialog from "./Dialog.svelte";
  import ProjectFields from "./ProjectFields.svelte";

  let tab = $state("general");
  let devices = $state<string[]>([]);
  const s = $derived(app.settings);
  const TABS = [
    ["general", "General"],
    ["import", "Adding audio"],
    ["playback", "Playback"],
    ["ddp", "DDP and PQ sheet"],
    ["keys", "Shortcuts"],
    ["defaults", "New projects"],
  ];

  function setDefault<K extends keyof ProjectSettings>(key: K, v: ProjectSettings[K]) {
    s.projectDefaults[key] = v;
    save();
  }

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

<Dialog title="Wyvern DDP settings" wide onclose={() => (app.dialog = null)}>
  <div class="settings-layout">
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
        <label class="row">Time display
          <select bind:value={s.timeDisplay} onchange={save}>
            <option value="msf">CD time (minutes:seconds:frames)</option>
            <option value="clock">Clock time (h:mm:ss.ms)</option>
          </select>
        </label>
        <label class="check"><input type="checkbox" bind:checked={s.discRemaining} onchange={save} /> Show the time left on the CD (or click the time)</label>
        <label class="check"><input type="checkbox" bind:checked={s.trackRemaining} onchange={save} /> Show the time left in the track (or click the track time)</label>
        <h4>Editing</h4>
        <label class="check"><input type="checkbox" bind:checked={s.snapToFrames} onchange={save} /> Snap edits to CD frames (1/75 s)</label>
        <label class="check"><input type="checkbox" bind:checked={s.snapToEdges} onchange={save} /> Snap to clip edges, markers and the playhead</label>
        <label class="check"><input type="checkbox" bind:checked={s.ripple} onchange={save} /> Moving or trimming a clip moves the clips after it</label>
        <h4>Projects</h4>
        <label class="check"><input type="checkbox" bind:checked={s.reopen} onchange={save} /> Reopen the projects that were open when Wyvern last closed</label>
        <h4>Updates</h4>
        <label class="check"><input type="checkbox" bind:checked={s.checkUpdatesAtLaunch} onchange={save} /> Check GitHub for a newer version when Wyvern starts</label>
        <p class="note">Only the app version is sent. You can also check at any time with Help, Check for Updates.</p>
      {:else if tab === "import"}
        <p class="note">How file names become track titles. Spacing between tracks is a project setting (File, Project Settings).</p>
        <label class="check"><input type="checkbox" bind:checked={s.sortOnImport} onchange={save} /> When adding several files, let me put them in order first</label>
        <h4>Titles</h4>
        <label class="check"><input type="checkbox" bind:checked={s.import.titles_from_filenames} onchange={save} /> Use file names as track titles</label>
        <label class="check"><input type="checkbox" bind:checked={s.import.remove_leading_numbers} onchange={save} disabled={!s.import.titles_from_filenames} /> Remove leading track numbers</label>
        <label class="check"><input type="checkbox" bind:checked={s.import.underscores_to_spaces} onchange={save} disabled={!s.import.titles_from_filenames} /> Turn underscores into spaces</label>
        <label class="check"><input type="checkbox" bind:checked={s.import.title_case} onchange={save} disabled={!s.import.titles_from_filenames} /> Capitalise each word</label>
        <h4>Markers</h4>
        <label class="row">Markers in WAV and AIFF files
          <select bind:value={s.markers} onchange={save}>
            <option value="ask">Ask each time</option>
            <option value="always">Always start tracks at them</option>
            <option value="never">Never use them</option>
          </select>
        </label>
        <p class="note">Markers set in another editor can start CD tracks, named after the marker.</p>
        <h4>Files</h4>
        <label class="row">Mono files play
          <select bind:value={s.import.mono} onchange={save}>
            <option value="both">On both sides</option>
            <option value="left">Left only</option>
            <option value="right">Right only</option>
          </select>
        </label>
      {:else if tab === "playback"}
        <label class="row">Output device
          <select value={s.device ?? ""} onchange={(e) => { s.device = e.currentTarget.value || null; api.setDevice(s.device); save(); }}>
            <option value="">System default</option>
            {#each devices as d (d)}<option value={d}>{d}</option>{/each}
          </select>
        </label>
        <label class="row">Sample rate
          <select bind:value={s.outputRate} onchange={() => { app.applyOutput(); save(); }}>
            <option value="project">Project rate, when the device can play it</option>
            <option value="device">The device's own rate</option>
          </select>
        </label>
        <label class="row">Buffer size
          <select bind:value={s.bufferSize} onchange={() => { app.applyOutput(); save(); }}>
            <option value={null}>The device's default</option>
            {#each [64, 128, 256, 512, 1024, 2048, 4096] as n (n)}<option value={n}>{n} frames</option>{/each}
          </select>
        </label>
        <p class="note">Wyvern resamples playback when the device runs at another rate. A size the device refuses falls back to its default. Smaller buffers respond sooner but may crackle.</p>
        <h4>Transition preview</h4>
        <label class="row">Play before the next track <span class="pair"><input type="number" min="1" max="30" bind:value={s.transitionPre} onchange={save} /> s</span></label>
        <label class="row">Play after it starts <span class="pair"><input type="number" min="1" max="30" bind:value={s.transitionPost} onchange={save} /> s</span></label>
        <label class="check"><input type="checkbox" bind:checked={s.transitionCountPause} onchange={save} /> Count the pause in the times</label>
        <p class="note">Off: both times are measured from index 01. On: the time before is measured from the start of the pause, so the whole pause plays.</p>
        <label class="check"><input type="checkbox" bind:checked={s.followPlayhead} onchange={save} /> Scroll the timeline to follow playback</label>
        <label class="check"><input type="checkbox" bind:checked={s.returnOnStop} onchange={save} /> Return to where playback started when stopping</label>
        <p class="note">Play or pause leaves the playhead where playback stops. Stop, in the transport, the Playback menu or with a key set under Shortcuts, can return it.</p>
        <h4>Meters</h4>
        <div class="parts">
          <label class="check"><input type="checkbox" bind:checked={s.meters.peak} onchange={save} /> Peak bars</label>
          <label class="check"><input type="checkbox" bind:checked={s.meters.hold} onchange={save} disabled={!s.meters.peak} /> Peak hold</label>
          <label class="check"><input type="checkbox" bind:checked={s.meters.ebu} onchange={save} /> EBU R128 loudness</label>
          <label class="check"><input type="checkbox" bind:checked={s.meters.lra} onchange={save} /> Loudness range</label>
          <label class="check"><input type="checkbox" bind:checked={s.meters.gonio} onchange={save} /> Goniometer</label>
          <label class="check"><input type="checkbox" bind:checked={s.meters.correlation} onchange={save} /> Correlation</label>
        </div>
        <label class="row">Peak hold time <span class="pair"><input type="number" min="0.5" max="30" step="0.5" bind:value={s.meters.holdSeconds} onchange={save} disabled={!s.meters.peak || !s.meters.hold} /> s</span></label>
        <label class="row">EBU R128 scale
          <select bind:value={s.meters.ebuScale} onchange={save} disabled={!s.meters.ebu}>
            <option value={9}>EBU +9 (-41 to -14 LUFS)</option>
            <option value={18}>EBU +18 (-59 to -5 LUFS)</option>
          </select>
        </label>
        <label class="check"><input type="checkbox" bind:checked={s.meters.keepIntegrated} onchange={() => { api.setMeterReset(!s.meters.keepIntegrated); save(); }} /> Keep integrated loudness running across stops</label>
        <p class="note">Off: integrated loudness, loudness range and the true-peak maximum start again each time playback starts. Either way, Reset meters starts them again.</p>
        <h4>Cycle</h4>
        <label class="check"><input type="checkbox" bind:checked={s.autoCycle} onchange={save} /> With no range set on the ruler, cycle around the playhead</label>
        <label class="row">Before the playhead <span class="pair"><input type="number" min="1" max="60" bind:value={s.autoCycleBefore} onchange={save} disabled={!s.autoCycle} /> s</span></label>
        <label class="row">After the playhead <span class="pair"><input type="number" min="1" max="60" bind:value={s.autoCycleAfter} onchange={save} disabled={!s.autoCycle} /> s</span></label>
      {:else if tab === "ddp"}
        <p class="note">The checksum file name, PQ sheet name, UPC repetition, PQ notes and DDP dither are project settings (File, Project Settings).</p>
        <label class="check"><input type="checkbox" bind:checked={s.verifyAfterWrite} onchange={save} /> Verify the image after writing it</label>
        <label class="check"><input type="checkbox" bind:checked={s.pqSheetAfterWrite} onchange={save} /> Save a PQ sheet PDF beside the image</label>
        <label class="check"><input type="checkbox" bind:checked={s.zipAfterWrite} onchange={save} /> Also pack the image into a ZIP file</label>
        <label class="check"><input type="checkbox" bind:checked={s.playAfterWrite} onchange={save} /> Start playback from the start of the disc when the image is written</label>
        <h4>PQ sheet</h4>
        <label class="row">Prepared by <input bind:value={s.createdBy} onchange={save} placeholder="Studio or engineer" /></label>
        <div class="row">Logo
          <span class="pair">
            {#if s.pqLogo}<span class="path" title={s.pqLogo}>{s.pqLogo.split(/[\\/]/).pop()}</span><button class="ghost" onclick={() => { s.pqLogo = null; save(); }}>Remove</button>
            {:else}<button onclick={logo}>Choose…</button>{/if}
          </span>
        </div>
        <label class="row">Logo height <span class="pair"><input type="number" min="5" max="40" bind:value={s.pqLogoHeight} onchange={save} /> mm</span></label>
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
      {:else if tab === "defaults"}
        <p class="note">New projects start with these. Change an open project's own settings with File, Project Settings.</p>
        <h4>Disc</h4>
        <ProjectFields section="disc" value={s.projectDefaults} set={setDefault} columns={{ ...defaultColumns(), ...s.projectDefaults.columns }} defaults />
        <h4>Adding audio</h4>
        <ProjectFields section="spacing" value={s.projectDefaults} set={setDefault} columns={{}} />
        <h4>DDP and PQ sheet</h4>
        <ProjectFields section="ddp" value={s.projectDefaults} set={setDefault} columns={{}} />
        <h4>Track table</h4>
        <ProjectFields section="columns" value={s.projectDefaults} set={setDefault} columns={{ ...defaultColumns(), ...s.projectDefaults.columns }} />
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
  .parts {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px 16px;
  }
  .path {
    color: var(--text);
    max-width: 220px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
