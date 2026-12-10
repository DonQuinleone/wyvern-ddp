<script lang="ts">
  import { app, keyName } from "../lib/store.svelte";
  import { msf, clock, SPF } from "../lib/time";
  import { api } from "../lib/api";
  import Icon from "./Icon.svelte";

  let { onprev, onnext }: { onprev: () => void; onnext: () => void } = $props();
  const doc = $derived(app.doc);
  const frame = $derived(doc ? Math.floor(doc.playhead / SPF) : 0);
  const track = $derived(doc ? doc.trackAt(frame) : -1);
  const t = $derived(doc && track >= 0 ? doc.project.tracks[track] : null);
  const rel = $derived(t ? frame - t.start : 0);
  const left = $derived(doc && track >= 0 ? Math.max(0, doc.trackEnd(track) - frame) : 0);
  /** Samples left on the CD under the playhead. */
  const discLeft = $derived(doc ? Math.max(0, doc.discEnd(doc.discOf(Math.max(0, track))) * SPF - doc.playhead) : 0);
  const main = $derived.by(() => {
    const remaining = app.settings.discRemaining;
    if (app.settings.timeDisplay === "msf") return remaining ? `−${msf(Math.ceil(discLeft / SPF))}` : msf(frame);
    return remaining ? `−${clock(discLeft)}` : clock(doc?.playhead ?? 0);
  });
  const index = $derived.by(() => {
    if (!t) return 0;
    if (frame < t.start) return 0;
    let k = 1;
    t.indexes.forEach((ix, n) => {
      if (frame >= ix) k = n + 2;
    });
    return k;
  });

  const key = (id: string) => (app.settings.keys[id] ? ` (${keyName(app.settings.keys[id])})` : "");

  function setVolume(e: Event) {
    app.settings.volumeDb = Number((e.currentTarget as HTMLInputElement).value);
    api.setVolume(app.settings.volumeDb <= -60 ? 0 : 10 ** (app.settings.volumeDb / 20));
  }
  // Only macOS draws its window buttons over the top bar; elsewhere the system title bar sits above it.
  const mac = navigator.userAgent.includes("Mac");
</script>

<header data-tauri-drag-region class:mac>
  <nav class="tabs" data-tauri-drag-region>
    {#each app.docs as d, i (d.uid)}
      <div class="tab" class:active={i === app.active}>
        <button class="ghost name" onclick={() => app.activate(i)} title={d.path ?? "Not saved yet"}>
          {d.name}{#if d.dirty}<span class="dirty" aria-label="unsaved">•</span>{/if}
        </button>
        <button class="ghost close" title="Close project" onclick={() => window.dispatchEvent(new CustomEvent("close-doc", { detail: i }))}>
          <Icon name="x" size={11} />
        </button>
      </div>
    {/each}
    <button class="ghost icon" title="New project" onclick={() => app.newDoc()}><Icon name="plus" size={13} /></button>
  </nav>

  <div class="transport" data-tauri-drag-region>
    <button class="ghost icon" title="Previous marker{key('prev-marker')}" onclick={onprev}><Icon name="prev" /></button>
    <button class="play" class:on={app.playing} title="{app.playing ? 'Pause' : 'Play'}{key('play')}" onclick={() => app.toggle()}>
      <Icon name={app.playing ? "pause" : "play"} />
    </button>
    <button class="ghost icon" title="Stop{key('stop')}" onclick={() => app.stopPlayback()}><Icon name="stop" size={14} /></button>
    <button class="ghost icon" title="Next marker{key('next-marker')}" onclick={onnext}><Icon name="next" /></button>
    <button
      class="ghost icon"
      class:on={doc?.cycle}
      title="Cycle the range set on the ruler{key('cycle')}. Drag on the ruler to set it."
      onclick={() => app.toggleCycle()}><Icon name="cycle" /></button
    >
    <button
      class="ghost icon"
      title="Preview the transition into the selected track{key('transition')}"
      disabled={!doc || doc.selection.kind !== "track" || doc.selection.index === 0}
      onclick={() => doc && doc.selection.kind === "track" && app.previewTransition(doc.selection.index)}><Icon name="transition" /></button
    >
  </div>

  <button class="clock" title="Switch between CD time and clock time" onclick={() => {
    app.settings.timeDisplay = app.settings.timeDisplay === "msf" ? "clock" : "msf";
    app.saveSettings();
  }}>
    <span
      role="button"
      tabindex="-1"
      class="big mono toggle"
      title="Switch between time into the CD and time left on it"
      onclick={(e) => {
        e.stopPropagation();
        app.settings.discRemaining = !app.settings.discRemaining;
        app.saveSettings();
      }}
      onkeydown={() => {}}>{main}</span
    >
    <span class="small">
      <span><em>Track</em> <b class="mono">{track >= 0 && doc ? String(doc.trackNo(track)).padStart(2, "0") : "--"}</b></span>
      <span><em>Index</em> <b class="mono">{String(index).padStart(2, "0")}</b></span>
      <span
        role="button"
        tabindex="-1"
        class="toggle"
        title="Switch between time into the track and time left"
        onclick={(e) => {
          e.stopPropagation();
          app.settings.trackRemaining = !app.settings.trackRemaining;
          app.saveSettings();
        }}
        onkeydown={() => {}}
      >
        {#if app.settings.trackRemaining}<em>Left in track</em> <b class="mono">−{msf(left)}</b>{:else}<em>In track</em> <b class="mono">{msf(rel)}</b>{/if}
      </span>
    </span>
  </button>

  <div class="right" data-tauri-drag-region>
    <label class="vol" title="Monitor volume {app.settings.volumeDb.toFixed(0)} dB">
      <Icon name="volume" />
      <input type="range" min="-60" max="0" step="1" value={app.settings.volumeDb} oninput={setVolume} onchange={() => app.saveSettings()} />
    </label>
    <button
      class="ghost icon"
      title="Switch light or dark"
      onclick={() => {
        app.settings.theme = app.theme === "dark" ? "light" : "dark";
        app.saveSettings();
      }}><Icon name={app.theme === "dark" ? "sun" : "moon"} /></button
    >
    <button class="ghost icon" title="Settings" onclick={() => (app.dialog = "settings")}><Icon name="gear" /></button>
  </div>
</header>

<style>
  header {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto minmax(0, 1fr);
    align-items: center;
    gap: 16px;
    height: 56px;
    padding: 0 12px;
    background: var(--panel);
    border-bottom: 1px solid var(--line);
  }
  header.mac {
    padding-left: 96px;
  }
  .tabs {
    display: flex;
    align-items: center;
    gap: 2px;
    overflow: hidden;
    min-width: 0;
  }
  .tab {
    display: flex;
    align-items: center;
    border-radius: var(--radius-s);
    min-width: 0;
  }
  .tab.active {
    background: var(--raised);
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .tab .name {
    max-width: 180px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--muted);
    padding-right: 2px;
  }
  .tab.active .name {
    color: var(--text);
    font-weight: 500;
  }
  .dirty {
    color: var(--accent);
    margin-left: 4px;
  }
  .close {
    padding: 0 6px;
    color: var(--faint);
    opacity: 0;
  }
  .tab:hover .close,
  .tab.active .close {
    opacity: 1;
  }
  .transport {
    display: flex;
    align-items: center;
    gap: 2px;
  }
  .play {
    width: 40px;
    height: 34px;
    border-radius: 17px;
    display: grid;
    place-items: center;
    padding: 0;
    margin: 0 4px;
    background: var(--accent);
    color: var(--accent-ink);
    border: 0;
  }
  .play.on {
    background: var(--playhead);
    color: #1a1200;
  }
  .clock {
    display: flex;
    align-items: center;
    gap: 14px;
    background: var(--sunken);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    padding: 4px 14px;
    height: 42px;
  }
  .big {
    font-size: 24px;
    font-weight: 500;
    letter-spacing: 0.02em;
    color: var(--playhead);
    min-width: 9.2ch;
    text-align: left;
  }
  .small {
    display: grid;
    grid-template-columns: auto auto;
    column-gap: 12px;
    font-size: 11px;
    text-align: left;
  }
  .small span:last-child {
    grid-column: 1 / -1;
  }
  .toggle {
    cursor: pointer;
    border-radius: 3px;
  }
  .toggle:hover em {
    color: var(--muted);
  }
  .small em {
    font-style: normal;
    color: var(--faint);
  }
  .small b {
    font-weight: 500;
    color: var(--muted);
  }
  .right {
    display: flex;
    justify-content: flex-end;
    align-items: center;
    gap: 4px;
  }
  .vol {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--muted);
    margin-right: 6px;
  }
  .vol input {
    width: 90px;
    accent-color: var(--accent);
  }
</style>
