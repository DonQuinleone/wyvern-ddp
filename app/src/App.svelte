<script lang="ts">
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { ask, open, save } from "@tauri-apps/plugin-dialog";
  import { api } from "./lib/api";
  import { exportsApi } from "./lib/exports";
  import { app, KEY_ACTIONS, keyName, type Doc } from "./lib/store.svelte";
  import { SPF } from "./lib/time";
  import TopBar from "./components/TopBar.svelte";
  import DiscStrip from "./components/DiscStrip.svelte";
  import Timeline from "./components/Timeline.svelte";
  import TrackTable from "./components/TrackTable.svelte";
  import Meters from "./components/Meters.svelte";
  import Inspector from "./components/Inspector.svelte";
  import StatusBar from "./components/StatusBar.svelte";
  import ProjectSettings from "./components/ProjectSettings.svelte";
  import SortFiles from "./components/SortFiles.svelte";
  import Settings from "./components/Settings.svelte";
  import Shortcuts from "./components/Shortcuts.svelte";
  import Manual from "./components/Manual.svelte";
  import WriteDdp from "./components/WriteDdp.svelte";
  import VerifyReport from "./components/VerifyReport.svelte";
  import Analysis from "./components/Analysis.svelte";
  import Exports from "./components/Exports.svelte";
  import FadeEditor from "./components/FadeEditor.svelte";
  import Icon from "./components/Icon.svelte";
  import Choice from "./components/Choice.svelte";
  import Updates from "./components/Updates.svelte";
  import { khz, PROJECT_RATES, type Verification } from "./lib/types";

  const AUDIO = ["wav", "wave", "aif", "aiff", "aifc", "flac", "mp3", "ogg", "oga"];
  const PICTURES = ["jpg", "jpeg", "png"];
  const isPicture = (p: string) => PICTURES.includes(p.split(".").pop()!.toLowerCase());
  let timeline: Timeline;
  /** What a drag over the window would do if dropped there. */
  let dropping = $state<"audio" | "cover" | null>(null);
  let split = $state(Number(localStorage.getItem("split") ?? 0.48));
  let report = $state<{ title: string; result: Verification; dir: string; onopen?: () => void } | null>(null);
  const doc = $derived(app.doc);
  const keyHint = (id: string) => (app.settings.keys[id] ? ` (${keyName(app.settings.keys[id])})` : "");

  $effect(() => {
    document.documentElement.dataset.theme = app.theme;
  });

  $effect(() => {
    const d = app.doc;
    const title = d ? `${d.name}${d.dirty ? " (edited)" : ""} - Wyvern DDP` : "Wyvern DDP";
    getCurrentWindow().setTitle(title).catch(() => {});
  });

  let sorting = $state<{ paths: string[]; done: (p: string[] | null) => void } | null>(null);

  async function addAudio(paths?: string[]) {
    const d = app.doc;
    if (!d) return;
    if (!paths) {
      const picked = await open({ multiple: true, filters: [{ name: "Audio", extensions: AUDIO }] });
      if (!picked) return;
      paths = picked as string[];
    }
    paths = paths.filter((p) => AUDIO.includes(p.split(".").pop()!.toLowerCase()));
    if (paths.length > 1 && app.settings.sortOnImport) {
      const list = paths;
      const sorted = await new Promise<string[] | null>((done) => (sorting = { paths: list, done }));
      sorting = null;
      if (!sorted) return;
      paths = sorted;
    }
    if (!paths.length) return;
    try {
      const rate = await projectRateFor(d, paths);
      if (rate == null) return;
      const markers = await useMarkers(paths);
      if (markers == null) return;
      const pairs = await joinPairs(paths);
      if (pairs == null) return;
      let project = d.snapshot;
      if (rate !== project.settings.sample_rate) project = await api.setProjectRate(project, rate);
      const p = await api.importAudio(project, paths, { ...d.importOptions, markers_to_tracks: markers, join_pairs: pairs });
      d.replace("Add audio", p);
      timeline?.zoomFit();
      app.notify("ok", `Added ${paths.length} ${paths.length === 1 ? "file" : "files"}.`);
    } catch (e) {
      app.notify("error", String(e));
    }
  }

  const fileName = (p: string) => p.split(/[\\/]/).pop() ?? p;

  /** Asks, file by file, what to do with audio at another rate than the project; null cancels. */
  async function projectRateFor(d: Doc, paths: string[]): Promise<number | null> {
    const rates = await api.probeRates(paths);
    let rate = d.project.settings.sample_rate;
    let settled = false;
    for (const [i, r] of rates.entries()) {
      if (r == null || r === rate || settled) continue;
      const others = rates.slice(i + 1).filter((x) => x != null && x !== rate).length;
      const message = [`${fileName(paths[i])} is at ${khz(r)}, and this project runs at ${khz(rate)}.`];
      if (PROJECT_RATES.includes(r) && d.project.sources.length)
        message.push(`Changing the project rate converts the audio already in it to ${khz(r)}. The DDP is always written at 44.1 kHz.`);
      const a = await app.choose({
        title: "Different sample rate",
        message,
        choices: [
          ...(PROJECT_RATES.includes(r) ? [{ id: "use", label: `Use ${khz(r)} as the project rate` }] : []),
          { id: "convert", label: `Convert to ${khz(rate)}`, primary: true },
        ],
        check: others ? "Apply to all files in this import" : undefined,
      });
      if (!a) return null;
      if (a.id === "use") rate = r;
      // After a change of project rate, files at other rates are converted to the new one.
      settled = a.checked;
    }
    return rate;
  }

  /** Whether mono files named as left and right channels become stereo clips; null cancels. */
  async function joinPairs(paths: string[]): Promise<boolean | null> {
    const pairs = await api.stereoPairs(paths).catch(() => []);
    if (!pairs.length) return false;
    const a = await app.choose({
      title: "Left and right files",
      message: [
        `${pairs.length === 1 ? "These mono files look" : `These ${pairs.length} pairs of mono files look`} like the left and right channels of ${pairs.length === 1 ? "a stereo recording" : "stereo recordings"}.`,
      ],
      list: pairs.map(([l, r]) => `${fileName(paths[l])} and ${fileName(paths[r])}`),
      choices: [
        { id: "separate", label: "Keep them separate" },
        { id: "join", label: pairs.length === 1 ? "Join them into a stereo clip" : "Join each pair into a stereo clip", primary: true },
      ],
    });
    return a ? a.id === "join" : null;
  }

  /** Whether markers inside the files start tracks, following the setting; null cancels. */
  async function useMarkers(paths: string[]): Promise<boolean | null> {
    const mode = app.settings.markers;
    if (mode === "never") return false;
    const found: string[] = [];
    let count = 0;
    for (const p of paths.filter((p) => /\.(wav|wave|aif|aiff|aifc)$/i.test(p))) {
      const marks = await exportsApi.fileMarkers(p).catch(() => []);
      count += marks.length;
      for (const [, label] of marks) found.push(`${fileName(p)}: ${label || "Unnamed marker"}`);
    }
    if (!count || mode === "always") return count > 0;
    const a = await app.choose({
      title: "Markers in the added files",
      message: [
        `${count === 1 ? "1 marker was" : `${count} markers were`} found. Each can start a CD track, named after the marker. A marker at the very start of a file names that file's track instead.`,
      ],
      list: found,
      choices: [
        { id: "ignore", label: "Ignore markers" },
        { id: "use", label: "Start tracks at markers", primary: true },
      ],
    });
    return a ? a.id === "use" : null;
  }

  async function openProject(path?: string) {
    if (!path) {
      const picked = await open({ filters: [{ name: "Wyvern project", extensions: ["wyvern"] }] });
      if (!picked) return;
      path = picked as string;
    }
    const existing = app.docs.findIndex((d) => d.path === path);
    if (existing >= 0) return app.activate(existing);
    try {
      const p = await api.openProject(path);
      const blank = app.doc && !app.doc.path && !app.doc.dirty && app.doc.project.clips.length === 0;
      if (blank) app.docs.splice(app.active, 1);
      app.newDoc(p, path);
      remember(path);
      setTimeout(() => timeline?.zoomFit());
    } catch (e) {
      app.notify("error", `Could not open the project: ${e}`);
    }
  }

  function remember(path: string) {
    app.settings.recent = [path, ...app.settings.recent.filter((r) => r !== path)].slice(0, 10);
    api.setRecent(app.settings.recent).catch(() => {});
    app.rememberSession();
  }

  async function openRecent(i: number) {
    const path = app.settings.recent[i];
    if (!path) return;
    if (!(await api.pathExists(path))) {
      app.settings.recent = app.settings.recent.filter((r) => r !== path);
      api.setRecent(app.settings.recent).catch(() => {});
      app.saveSettings();
      return app.notify("error", `${path} is no longer there, so it was removed from the recent list.`);
    }
    openProject(path);
  }

  async function restoreSession() {
    if (!app.settings.reopen) return;
    for (const path of app.settings.session) if (await api.pathExists(path)) await openProject(path);
  }

  async function saveProject(as = false): Promise<boolean> {
    const d = app.doc;
    if (!d) return false;
    let path = d.path;
    if (!path || as) {
      const picked = await save({
        defaultPath: `${d.project.album.text.title || "Untitled"}.wyvern`,
        filters: [{ name: "Wyvern project", extensions: ["wyvern"] }],
      });
      if (!picked) return false;
      path = picked.endsWith(".wyvern") ? picked : `${picked}.wyvern`;
    }
    try {
      await api.saveProject(path, d.snapshot);
      d.path = path;
      d.markSaved();
      remember(path);
      app.notify("ok", `Saved ${d.name}.`);
      return true;
    } catch (e) {
      app.notify("error", `Could not save: ${e}`);
      return false;
    }
  }

  async function closeDoc(i: number) {
    const d = app.docs[i];
    if (d?.dirty) {
      const keep = await ask(`Save changes to ${d.name} before closing?`, { title: "Unsaved changes", kind: "warning", okLabel: "Save", cancelLabel: "Discard" });
      if (keep) {
        app.activate(i);
        if (!(await saveProject())) return;
      }
    }
    app.closeDoc(i);
    app.rememberSession();
  }

  // A damaged image opens only when the user asks for it after seeing the check.
  async function openDdp() {
    const dir = await open({ directory: true, title: "Choose a DDP folder" });
    if (!dir) return;
    try {
      const result = await api.verifyDdp(dir as string);
      if (result.ok) return openCheckedDdp(dir as string, result);
      report = { title: "DDP image check", result, dir: dir as string, onopen: result.project ? () => openCheckedDdp(dir as string, result) : undefined };
    } catch (e) {
      app.notify("error", `Could not open the DDP image: ${e}`);
    }
  }

  async function openCheckedDdp(dir: string, result: Verification) {
    report = null;
    try {
      const p = result.project ?? (await api.importDdp(dir));
      app.newDoc(p);
      app.doc!.markUnsaved();
      setTimeout(() => timeline?.zoomFit());
      const sums = result.findings.filter((f) => f.level === "ok" && f.message.startsWith("MD5 ")).length;
      const checked = !result.ok
        ? "It has problems, shown in the check."
        : sums
          ? `${sums === 1 ? "Its MD5 checksum matches" : `All ${sums} MD5 checksums match`}.`
          : "It has no MD5 checksum file, so its audio was not checked.";
      app.notify(result.ok && sums ? "ok" : "info", `Opened the DDP image as a new project. ${checked}`);
    } catch (e) {
      app.notify("error", `Could not open the DDP image: ${e}`);
    }
  }

  async function verifyDdp() {
    const dir = await open({ directory: true, title: "Choose a DDP folder to verify" });
    if (!dir) return;
    try {
      const result = await api.verifyDdp(dir as string);
      report = { title: "DDP image check", result, dir: dir as string };
    } catch (e) {
      app.notify("error", String(e));
    }
  }

  async function chooseCover() {
    if (!doc) return;
    const f = await open({ filters: [{ name: "Pictures", extensions: PICTURES }] });
    if (f) doc.setCover(f as string, doc.albumDisc);
  }

  /** The CD whose cover area is under a drop position, or null. */
  function coverAt(pos: { x: number; y: number }): number | null {
    const dpr = window.devicePixelRatio || 1;
    const el = document.elementFromPoint(pos.x / dpr, pos.y / dpr)?.closest<HTMLElement>("[data-cover-drop]");
    return el ? Number(el.dataset.coverDrop) : null;
  }

  function markers() {
    return doc ? doc.markers().map((f) => f * SPF) : [];
  }

  // Marker jumps scroll the timeline and select the track they land in, like clicking its row.
  function goTo(s: number) {
    if (!doc) return;
    app.seek(s);
    timeline?.reveal(s);
    const i = doc.trackAt(Math.round(s / SPF));
    if (i >= 0) {
      doc.selection = { kind: "track", index: i };
      doc.rows = [i];
    }
  }

  function prevMarker() {
    if (!doc) return;
    const m = markers().filter((s) => s < doc.playhead - SPF * 4);
    goTo(m.at(-1) ?? 0);
  }

  function nextMarker() {
    if (!doc) return;
    const m = markers().find((s) => s > doc.playhead);
    if (m != null) goTo(m);
  }

  /** Ends the track under the frame there: the next track's pause starts at the frame. */
  function endTrackAt(f: number) {
    if (!doc) return;
    const i = doc.trackAt(f);
    const next = doc.project.tracks[i + 1];
    if (i < 0 || f <= doc.project.tracks[i].start) return;
    if (!next) {
      doc.edit("Move end", (p) => (p.end = f));
      return;
    }
    if (f >= next.start) return;
    doc.edit("End track", (p) => (p.tracks[i + 1].pregap = Math.max(f, Math.max(p.tracks[i].start, ...p.tracks[i].indexes) + 1)));
  }

  function selectAll() {
    if (!doc) return;
    doc.selection = { kind: "clips", ids: doc.project.clips.map((c) => c.id) };
  }

  // Delete takes the clips' track markers too; Shift deletes only the clips, Alt also closes the gap.
  function deleteSelection(e?: KeyboardEvent) {
    if (!doc) return;
    if (doc.selection.kind === "clips") timeline.deleteClips(doc.selection.ids, e?.shiftKey ? "clips" : e?.altKey ? "close" : "markers");
    else if (doc.selection.kind === "track") timeline.deleteTrack(doc.selection.index);
  }

  const commands: Record<string, () => void> = {
    settings: () => (app.dialog = "settings"),
    "project-settings": () => (app.dialog = "project-settings"),
    new: () => app.newDoc(),
    open: () => openProject(),
    close: () => closeDoc(app.active),
    save: () => saveProject(),
    "save-as": () => saveProject(true),
    backup: () => (app.dialog = "backup"),
    "import-audio": () => addAudio(),
    "import-ddp": () => openDdp(),
    "import-cue": () => (app.dialog = "import-cue"),
    "set-cover": () => chooseCover(),
    markers: () => (app.dialog = "markers"),
    "write-ddp": () => (app.dialog = "ddp"),
    "verify-ddp": () => verifyDdp(),
    "export-tracks": () => (app.dialog = "export-tracks"),
    "export-disc": () => (app.dialog = "export-disc"),
    "export-cue": () => (app.dialog = "export-cue"),
    "export-pq": () => (app.dialog = "export-pq"),
    "export-csv": () => (app.dialog = "export-csv"),
    undo: () => doc?.undo(),
    redo: () => doc?.redo(),
    "select-all": selectAll,
    slice: () => doc && timeline.splitAt([doc.playhead]),
    "slice-track": () => {
      if (!doc) return;
      timeline.splitAt([doc.playhead]);
      timeline.addTrackAt(Math.round(doc.playhead / SPF));
    },
    "slice-markers": () => doc && timeline.splitAt(doc.project.tracks.slice(1).map((t) => (t.pregap ?? t.start) * SPF)),
    normalize: () => (app.dialog = "normalize"),
    "find-peaks": () => (app.dialog = "peaks"),
    pauses: () => (app.dialog = "pauses"),
    play: () => app.toggle(),
    stop: () => app.stopPlayback(),
    "prev-marker": prevMarker,
    "next-marker": nextMarker,
    cycle: () => app.toggleCycle(),
    transition: () => doc?.selection.kind === "track" && app.previewTransition(doc.selection.index),
    "zoom-in": () => timeline.zoom(0.6),
    "zoom-out": () => timeline.zoom(1 / 0.6),
    "zoom-fit": () => timeline.zoomFit(),
    "wave-taller": () => doc && (doc.view.amp = Math.min(16, doc.view.amp * 1.5)),
    "wave-shorter": () => doc && (doc.view.amp = Math.max(0.25, doc.view.amp / 1.5)),
    theme: () => {
      app.settings.theme = app.theme === "dark" ? "light" : "dark";
      app.saveSettings();
    },
    shortcuts: () => (app.dialog = "shortcuts"),
    manual: () => (app.dialog = "manual"),
    "check-updates": () => (app.dialog = "updates"),
    "recent-clear": () => {
      app.settings.recent = [];
      api.setRecent([]).catch(() => {});
      app.saveSettings();
    },
  };

  function typing(e: Event) {
    const t = e.target as HTMLElement;
    return t.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(t.tagName);
  }

  // Single-key shortcuts never fire while a field has focus, so typing a title is always safe.
  function onKey(e: KeyboardEvent) {
    if (typing(e) || app.dialog || app.choice || e.metaKey || e.ctrlKey) return;
    if (!doc) return;
    const actions: Record<string, () => void> = {
      play: () => app.toggle(),
      stop: commands.stop,
      "play-track": () => app.play(doc.selection.kind === "track" ? doc.project.tracks[doc.selection.index].start * SPF : 0),
      "prev-marker": prevMarker,
      "next-marker": nextMarker,
      "go-start": () => goTo(0),
      "go-end": () => goTo(doc.project.end * SPF),
      cycle: commands.cycle,
      transition: commands.transition,
      "add-track": () => timeline.addTrackAt(Math.round(doc.playhead / SPF)),
      "add-index": () => timeline.addIndexAt(Math.round(doc.playhead / SPF)),
      slice: commands.slice,
      delete: () => deleteSelection(e),
      mute: () => doc.selection.kind === "clips" && timeline.toggleMute(doc.selection.ids),
      "track-end": () => endTrackAt(Math.round(doc.playhead / SPF)),
      "wave-taller": commands["wave-taller"],
      "wave-shorter": commands["wave-shorter"],
      "nudge-left": () => timeline.nudge(e.shiftKey ? -75 : -1),
      "nudge-right": () => timeline.nudge(e.shiftKey ? 75 : 1),
      deselect: () => (doc.selection = { kind: "none" }),
      "zoom-in": commands["zoom-in"],
      "zoom-out": commands["zoom-out"],
      shortcuts: commands.shortcuts,
    };
    const norm = (k: string) => (k.length === 1 ? k.toLowerCase() : k);
    const keys = app.settings.keys;
    let id = KEY_ACTIONS.find((a) => norm(keys[a.id] ?? "") === norm(e.key))?.id;
    // Fixed aliases for keys that share a key cap with a default.
    if (!id && e.key === "Backspace" && keys.delete === "Delete") id = "delete";
    if (!id && e.key === "+" && keys["zoom-in"] === "=") id = "zoom-in";
    if (!id && (e.key === "<" || e.key === ">")) id = e.key === "<" ? "nudge-left" : "nudge-right";
    const f = id && actions[id];
    if (f) {
      e.preventDefault();
      f();
    }
  }

  function onCopy(e: ClipboardEvent) {
    if (typing(e) || app.dialog || app.choice) return;
    if (timeline?.copyClips()) e.preventDefault();
  }

  function onPaste(e: ClipboardEvent) {
    if (typing(e) || app.dialog || app.choice) return;
    if (timeline?.pasteClips()) e.preventDefault();
  }

  function startResize(e: PointerEvent) {
    const host = (e.currentTarget as HTMLElement).parentElement!;
    const r = host.getBoundingClientRect();
    const move = (ev: PointerEvent) => {
      split = Math.min(0.8, Math.max(0.2, (ev.clientY - r.top) / r.height));
    };
    const up = () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
      localStorage.setItem("split", String(split));
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
  }

  onMount(() => {
    app.init().then(restoreSession);
    const offs: (() => void)[] = [];
    listen<string>("menu", (e) => {
      if (e.payload.startsWith("recent:")) openRecent(Number(e.payload.slice(7)));
      else commands[e.payload]?.();
    }).then((f) => offs.push(f));
    getCurrentWebview()
      .onDragDropEvent((e) => {
        const t = e.payload.type;
        if (t === "enter" || t === "over") dropping = coverAt(e.payload.position) != null ? "cover" : "audio";
        else if (t === "leave") dropping = null;
        else if (t === "drop") {
          dropping = null;
          const paths = e.payload.paths;
          const project = paths.find((p) => p.endsWith(".wyvern"));
          const picture = paths.find(isPicture);
          const disc = coverAt(e.payload.position);
          if (picture && disc != null) app.doc?.setCover(picture, disc);
          else if (project) openProject(project);
          else if (picture && !paths.some((p) => AUDIO.includes(p.split(".").pop()!.toLowerCase())))
            app.notify("info", "To use a picture as the cover, drop it on the cover picture in the disc details, or choose File, Set Cover Picture.");
          else addAudio(paths);
        }
      })
      .then((f) => offs.push(f));
    const close = (e: Event) => closeDoc((e as CustomEvent<number>).detail);
    window.addEventListener("close-doc", close);
    getCurrentWindow()
      .onCloseRequested(async (e) => {
        const dirty = app.docs.filter((d) => d.dirty);
        if (!dirty.length) return;
        const leave = await ask(`${dirty.length === 1 ? `${dirty[0].name} has` : `${dirty.length} projects have`} unsaved changes. Quit anyway?`, {
          title: "Unsaved changes",
          kind: "warning",
          okLabel: "Quit",
          cancelLabel: "Keep working",
        });
        if (!leave) e.preventDefault();
      })
      .then((f) => offs.push(f));
    return () => {
      offs.forEach((f) => f());
      window.removeEventListener("close-doc", close);
    };
  });
</script>

<svelte:window onkeydown={onKey} oncopy={onCopy} onpaste={onPaste} oncontextmenu={(e) => typing(e) || e.preventDefault()} />

<div class="shell">
  <TopBar onprev={prevMarker} onnext={nextMarker} />
  <DiscStrip />
  <div class="main">
    <div class="work" style:grid-template-rows="{split}fr 6px {1 - split}fr">
      <div class="pane timeline-pane">
        <div class="toolbar">
          <button onclick={() => addAudio()}><Icon name="plus" size={13} /> Add audio files</button>
          <span class="sep"></span>
          <button class="ghost icon" class:on={app.settings.snapToEdges} title="Snap to edges and markers" onclick={() => { app.settings.snapToEdges = !app.settings.snapToEdges; app.saveSettings(); }}><Icon name="snap" /></button>
          <button class="ghost icon" class:on={app.settings.ripple} title="Ripple: moving a clip moves the clips after it" onclick={() => { app.settings.ripple = !app.settings.ripple; app.saveSettings(); }}><Icon name="ripple" /></button>
          <button class="ghost icon" class:on={app.settings.followPlayhead} title="Follow playback" onclick={() => { app.settings.followPlayhead = !app.settings.followPlayhead; app.saveSettings(); }}><Icon name="follow" /></button>
          <span class="grow"></span>
          <button class="ghost icon" title="Zoom out" onclick={commands["zoom-out"]}><Icon name="zoomout" /></button>
          <button class="ghost icon" title="Zoom in" onclick={commands["zoom-in"]}><Icon name="zoomin" /></button>
          <button class="ghost icon" title="Zoom to fit" onclick={commands["zoom-fit"]}><Icon name="fit" /></button>
          <span class="sep"></span>
          <button class="ghost icon" title="Shorter waveforms{keyHint('wave-shorter')}" onclick={commands["wave-shorter"]}><Icon name="shorter" /></button>
          <button class="ghost icon" title="Taller waveforms{keyHint('wave-taller')}" onclick={commands["wave-taller"]}><Icon name="taller" /></button>
          <span class="sep"></span>
          <button class="primary" onclick={() => (app.dialog = "ddp")} disabled={!doc?.project.tracks.length}><Icon name="disc" size={14} /> Write DDP</button>
        </div>
        <Timeline bind:this={timeline} />
      </div>
      <div class="splitter" role="separator" aria-orientation="horizontal" onpointerdown={startResize}></div>
      <div class="pane">
        <TrackTable onaddindex={(f) => timeline.addIndexAt(f)} />
      </div>
    </div>
    <aside>
      <Meters />
      <hr />
      <Inspector />
    </aside>
  </div>
  <StatusBar />
</div>

{#if dropping}
  <div class="drop"><p>{dropping === "cover" ? "Drop a JPEG or PNG picture to use it as the cover" : "Drop to add audio, or a .wyvern file to open it"}</p></div>
{/if}

{#if app.progress}
  <div class="progress" role="status">
    <span>{app.progress.label}</span>
    <div class="pbar"><div style:width="{app.progress.fraction * 100}%"></div></div>
    <button class="ghost" onclick={() => api.cancel()}>Cancel</button>
  </div>
{/if}

<div class="notices" aria-live="polite">
  {#each app.notices as n (n.id)}
    <div class="notice {n.kind}">{n.text}</div>
  {/each}
</div>

{#if sorting}
  <SortFiles paths={sorting.paths} ondone={sorting.done} />
{/if}

{#if app.dialog === "settings"}
  <Settings />
{:else if app.dialog === "project-settings"}
  <ProjectSettings />
{:else if app.dialog === "shortcuts"}
  <Shortcuts />
{:else if app.dialog === "manual"}
  <Manual />
{:else if app.dialog === "updates"}
  <Updates />
{:else if app.dialog === "ddp"}
  <WriteDdp onreport={(r) => (report = r)} />
{:else if app.dialog === "fades" && app.fades}
  <FadeEditor />
{:else if app.dialog === "normalize" || app.dialog === "peaks" || app.dialog === "pauses" || app.dialog === "clip"}
  <Analysis mode={app.dialog} />
{:else if app.dialog && (app.dialog.startsWith("export") || ["backup", "import-cue", "markers"].includes(app.dialog))}
  <Exports mode={app.dialog!} onopened={() => setTimeout(() => timeline?.zoomFit())} />
{/if}

{#if report}
  <VerifyReport {...report} onclose={() => (report = null)} />
{/if}

{#if app.choice}
  {#key app.choice}
    <Choice choice={app.choice} />
  {/key}
{/if}

<style>
  .shell {
    display: grid;
    grid-template-rows: auto auto 1fr auto;
    height: 100%;
  }
  .main {
    display: grid;
    grid-template-columns: 1fr 320px;
    min-height: 0;
  }
  .work {
    display: grid;
    min-height: 0;
    min-width: 0;
  }
  .pane {
    min-height: 0;
    overflow: hidden;
    background: var(--bg);
  }
  .timeline-pane {
    display: grid;
    grid-template-rows: auto 1fr;
  }
  .toolbar {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 6px 10px;
    border-bottom: 1px solid var(--line);
    background: var(--panel);
  }
  .toolbar button:not(.icon) {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .sep {
    width: 1px;
    height: 18px;
    background: var(--line);
    margin: 0 6px;
  }
  .grow {
    flex: 1;
  }
  .splitter {
    cursor: row-resize;
    background: var(--panel);
    border-top: 1px solid var(--line);
    border-bottom: 1px solid var(--line);
  }
  aside {
    overflow: auto;
    background: var(--panel);
    border-left: 1px solid var(--line);
  }
  aside hr {
    border: 0;
    border-top: 1px solid var(--line);
    margin: 0;
  }
  .drop {
    position: fixed;
    inset: 8px;
    z-index: 60;
    display: grid;
    place-items: center;
    border: 2px dashed var(--accent);
    border-radius: 12px;
    background: color-mix(in srgb, var(--accent) 10%, transparent);
    pointer-events: none;
  }
  .drop p {
    font-size: 16px;
    font-weight: 500;
    background: var(--panel);
    padding: 10px 18px;
    border-radius: 8px;
  }
  .progress {
    position: fixed;
    left: 50%;
    bottom: 40px;
    transform: translateX(-50%);
    z-index: 70;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 14px;
    min-width: 380px;
    background: var(--raised);
    border: 1px solid var(--line-strong);
    border-radius: 10px;
    box-shadow: var(--shadow);
  }
  .pbar {
    flex: 1;
    height: 6px;
    border-radius: 3px;
    background: var(--sunken);
    overflow: hidden;
  }
  .pbar div {
    height: 100%;
    background: var(--accent);
    transition: width 0.1s linear;
  }
  .notices {
    position: fixed;
    right: 16px;
    bottom: 40px;
    z-index: 80;
    display: flex;
    flex-direction: column;
    gap: 8px;
    max-width: 420px;
  }
  .notice {
    padding: 10px 14px;
    border-radius: 8px;
    background: var(--raised);
    border: 1px solid var(--line-strong);
    border-left: 3px solid var(--accent);
    box-shadow: var(--shadow);
    animation: slide 0.18s var(--ease);
  }
  .notice.error {
    border-left-color: var(--error);
  }
  .notice.ok {
    border-left-color: var(--ok);
  }
  @keyframes slide {
    from {
      opacity: 0;
      transform: translateY(6px);
    }
  }
</style>
