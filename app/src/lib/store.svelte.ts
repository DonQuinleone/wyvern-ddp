import { listen } from "@tauri-apps/api/event";
import { api, type UpdateCheck } from "./api";
import { RATE, roundToFrame, SPF } from "./time";
import type { Album, ImportOptions, Issue, Meters, Project, ProjectSettings, TextKey } from "./types";
import { emptyProject, defaultProjectSettings } from "./types";

export type Theme = "dark" | "light" | "system";
export type MarkerChoice = "ask" | "always" | "never";

/** Title clean-up and mono handling; the spacing half of ImportOptions lives in ProjectSettings. */
export type TitleOptions = Pick<ImportOptions, "titles_from_filenames" | "remove_leading_numbers" | "underscores_to_spaces" | "title_case" | "mono">;

export interface MeterSettings {
  peak: boolean;
  hold: boolean;
  /** Momentary, short-term and integrated loudness. */
  ebu: boolean;
  lra: boolean;
  gonio: boolean;
  correlation: boolean;
  holdSeconds: number;
  /** EBU R128 bar scale: +9 or +18 LU around the -23 LUFS target. */
  ebuScale: 9 | 18;
  /** Keep integrated loudness running across stops instead of restarting it on play. */
  keepIntegrated: boolean;
}

export const defaultMeters = (): MeterSettings => ({
  peak: true,
  hold: true,
  ebu: true,
  lra: true,
  gonio: true,
  correlation: true,
  holdSeconds: 2,
  ebuScale: 18,
  keepIntegrated: false,
});

export interface Settings {
  theme: Theme;
  import: TitleOptions;
  /** Whether markers inside added WAV and AIFF files start CD tracks. */
  markers: MarkerChoice;
  checkUpdatesAtLaunch: boolean;
  /** Copied into each new project. */
  projectDefaults: ProjectSettings;
  volumeDb: number;
  device: string | null;
  /** Open the device at the project rate when it can play it, or always at its own default rate. */
  outputRate: "project" | "device";
  /** Frames per audio callback; null leaves it to the device. */
  bufferSize: number | null;
  snapToFrames: boolean;
  snapToEdges: boolean;
  ripple: boolean;
  followPlayhead: boolean;
  /** Stop puts the playhead back where playback started. */
  returnOnStop: boolean;
  transitionPre: number;
  transitionPost: number;
  /** Measure the time before a transition from the pause start rather than from index 01. */
  transitionCountPause: boolean;
  /** Seconds played either side of a fade when auditioning it in the fade editor. */
  fadePre: number;
  fadePost: number;
  /** Turning on cycle with no range set cycles the seconds around the playhead. */
  autoCycle: boolean;
  autoCycleBefore: number;
  autoCycleAfter: number;
  previewSeconds: number;
  verifyAfterWrite: boolean;
  zipAfterWrite: boolean;
  pqSheetAfterWrite: boolean;
  /** Play from the start of the written CD once a DDP image is written. */
  playAfterWrite: boolean;
  pqLogo: string | null;
  pqLogoHeight: number;
  createdBy: string;
  timeDisplay: "msf" | "clock";
  /** Show the time left in the current track rather than the time into it. */
  trackRemaining: boolean;
  /** Show the time left on the CD rather than the time into it. */
  discRemaining: boolean;
  meters: MeterSettings;
  /** Offer to reorder several files before adding them. */
  sortOnImport: boolean;
  recent: string[];
  /** Single-key shortcuts: action id to KeyboardEvent.key. */
  keys: Record<string, string>;
  reopen: boolean;
  session: string[];
}

export const KEY_ACTIONS: { id: string; label: string; group: string; key: string }[] = [
  { id: "play", label: "Play or pause", group: "Playback", key: " " },
  { id: "stop", label: "Stop", group: "Playback", key: "" },
  { id: "play-track", label: "Play the selected track from its start", group: "Playback", key: "Enter" },
  { id: "prev-marker", label: "Previous marker", group: "Playback", key: "ArrowLeft" },
  { id: "next-marker", label: "Next marker", group: "Playback", key: "ArrowRight" },
  { id: "go-start", label: "Start of the disc", group: "Playback", key: "Home" },
  { id: "go-end", label: "End of the disc", group: "Playback", key: "End" },
  { id: "cycle", label: "Cycle the range set on the ruler", group: "Playback", key: "c" },
  { id: "transition", label: "Preview the transition into the selected track", group: "Playback", key: "t" },
  { id: "add-track", label: "Add a track marker at the playhead", group: "Editing", key: "m" },
  { id: "add-index", label: "Add an index at the playhead", group: "Editing", key: "i" },
  { id: "slice", label: "Split clips at the playhead", group: "Editing", key: "s" },
  { id: "delete", label: "Delete the selected clips with their track markers, or the selected track marker", group: "Editing", key: "Delete" },
  { id: "mute", label: "Mute or unmute the selected clips", group: "Editing", key: "u" },
  { id: "track-end", label: "End the track at the playhead (its pause starts here)", group: "Editing", key: "e" },
  { id: "nudge-left", label: "Nudge selected clips one frame earlier", group: "Editing", key: "," },
  { id: "nudge-right", label: "Nudge selected clips one frame later", group: "Editing", key: "." },
  { id: "deselect", label: "Clear the selection", group: "Editing", key: "Escape" },
  { id: "zoom-in", label: "Zoom in", group: "Timeline", key: "=" },
  { id: "zoom-out", label: "Zoom out", group: "Timeline", key: "-" },
  { id: "wave-taller", label: "Taller waveforms", group: "Timeline", key: "]" },
  { id: "wave-shorter", label: "Shorter waveforms", group: "Timeline", key: "[" },
  { id: "shortcuts", label: "Show keyboard shortcuts", group: "Timeline", key: "?" },
];

export const keyName = (k: string) =>
  ({ " ": "Space", ArrowLeft: "Left", ArrowRight: "Right", ArrowUp: "Up", ArrowDown: "Down", Escape: "Esc", Enter: "Return" })[k] ??
  (k.length === 1 ? k.toUpperCase() : k);

export const defaultImport = (): TitleOptions => ({
  titles_from_filenames: true,
  remove_leading_numbers: true,
  underscores_to_spaces: true,
  title_case: false,
  mono: "both",
});

export function orderColumns(order: string[]) {
  const rank = (k: string) => {
    const i = order.indexOf(k);
    return i < 0 ? order.length + COLUMNS.findIndex((c) => c.key === k) : i;
  };
  return [...COLUMNS].sort((a, b) => rank(a.key) - rank(b.key));
}

export const defaultColumns = (): Record<string, boolean> =>
  Object.fromEntries(COLUMNS.map((c) => [c.key, !["songwriter", "composer", "arranger", "message"].includes(c.key)]));

export const COLUMNS: { key: string; label: string }[] = [
  { key: "title", label: "Title" },
  { key: "performer", label: "Performer" },
  { key: "start", label: "Start" },
  { key: "pregap", label: "Pause" },
  { key: "length", label: "Length" },
  { key: "isrc", label: "ISRC" },
  { key: "songwriter", label: "Songwriter" },
  { key: "composer", label: "Composer" },
  { key: "arranger", label: "Arranger" },
  { key: "message", label: "Message" },
  { key: "flags", label: "Flags" },
];

export const defaultSettings = (): Settings => ({
  theme: "dark",
  import: defaultImport(),
  markers: "ask",
  checkUpdatesAtLaunch: false,
  projectDefaults: { ...defaultProjectSettings(), columns: defaultColumns() },
  volumeDb: 0,
  device: null,
  outputRate: "project",
  bufferSize: null,
  snapToFrames: true,
  snapToEdges: true,
  ripple: false,
  followPlayhead: true,
  returnOnStop: false,
  transitionPre: 5,
  transitionPost: 5,
  transitionCountPause: false,
  fadePre: 2,
  fadePost: 2,
  autoCycle: false,
  autoCycleBefore: 5,
  autoCycleAfter: 5,
  previewSeconds: 10,
  verifyAfterWrite: true,
  zipAfterWrite: false,
  pqSheetAfterWrite: true,
  playAfterWrite: false,
  pqLogo: null,
  pqLogoHeight: 14,
  createdBy: "",
  timeDisplay: "msf",
  trackRemaining: false,
  discRemaining: false,
  meters: defaultMeters(),
  sortOnImport: false,
  recent: [],
  keys: Object.fromEntries(KEY_ACTIONS.map((a) => [a.id, a.key])),
  reopen: true,
  session: [],
});

const HISTORY = 200;

/** Settings files from before project settings existed kept these app-wide. */
function legacyDefaults(saved: Record<string, any>): Partial<ProjectSettings> {
  const out: Partial<ProjectSettings> = {};
  const imp = saved.import ?? {};
  for (const k of ["pause_frames", "before_first_track", "before_track", "after_track", "after_last_track", "new_lane_per_file"] as const)
    if (imp[k] != null) (out as any)[k] = imp[k];
  if (saved.maxMinutes != null) out.max_minutes = saved.maxMinutes;
  if (saved.maxSeconds != null) out.max_seconds = saved.maxSeconds;
  if (saved.checksumFile) out.checksum_file = saved.checksumFile;
  if (saved.upcOnEveryEntry != null) out.upc_on_every_entry = saved.upcOnEveryEntry;
  if (saved.pqText) out.pq_notes = saved.pqText;
  if (saved.columns) out.columns = saved.columns;
  return out;
}

/** Options for laying out added audio: spacing from the project, title clean-up from the app. */
export function importOptions(s: ProjectSettings): ImportOptions {
  return {
    ...$state.snapshot(app.settings.import),
    pause_frames: s.pause_frames,
    before_first_track: s.before_first_track,
    before_track: s.before_track,
    after_track: s.after_track,
    after_last_track: s.after_last_track,
    new_lane_per_file: s.new_lane_per_file,
    markers_to_tracks: false,
  };
}

export interface Choice {
  title: string;
  message: string[];
  /** Shown as a list under the message, such as marker names. */
  list?: string[];
  choices: { id: string; label: string; primary?: boolean }[];
  /** Label of a checkbox whose state comes back with the answer. */
  check?: string;
}

export interface Answer {
  id: string;
  checked: boolean;
}

export type Selection =
  | { kind: "none" }
  | { kind: "clips"; ids: number[] }
  | { kind: "track"; index: number }
  | { kind: "album"; disc?: number };

/** Index of the first track of each CD; a project always has at least one CD. */
export function discFirsts(p: Project): number[] {
  return [0, ...p.tracks.flatMap((t, i) => (i > 0 && t.new_disc ? [i] : []))];
}

/** Album data of CD k: the project's for CD 1, else the first track's. */
export function discAlbum(p: Project, k: number): Album {
  return k === 0 ? p.album : (p.tracks[discFirsts(p)[k]]?.new_disc ?? p.album);
}

export class Doc {
  project = $state<Project>(emptyProject());
  path = $state<string | null>(null);
  dirty = $state(false);
  selection = $state<Selection>({ kind: "none" });
  /** Selected table rows, for multi-row operations. */
  rows = $state<number[]>([]);
  playhead = $state(0);
  view = $state({ start: 0, spp: 2048, amp: 1 });
  loop = $state<[number, number] | null>(null);
  cycle = $state(false);
  issues = $state<Issue[]>([]);
  undoStack: { label: string; json: string }[] = [];
  redoStack: { label: string; json: string }[] = [];
  canUndo = $state(false);
  canRedo = $state(false);
  uid = Math.random().toString(36).slice(2);
  /** The project as last saved or opened; the document is edited only while it differs. */
  private saved: string;

  constructor(project?: Project, path: string | null = null) {
    if (project) this.project = project;
    this.path = path;
    this.saved = JSON.stringify(this.snapshot);
  }

  markSaved() {
    this.saved = JSON.stringify(this.snapshot);
    this.dirty = false;
  }

  /** For projects that came from somewhere other than a saved file, such as a DDP image. */
  markUnsaved() {
    this.saved = "";
    this.dirty = true;
  }

  get name(): string {
    if (this.path) return this.path.split(/[\\/]/).pop()!.replace(/\.wyvern$/, "");
    return this.project.album.text.title || "Untitled";
  }

  get snapshot(): Project {
    return $state.snapshot(this.project) as Project;
  }

  /** Applies an undoable change to the project. */
  edit(label: string, fn: (p: Project) => void) {
    this.undoStack.push({ label, json: JSON.stringify(this.snapshot) });
    if (this.undoStack.length > HISTORY) this.undoStack.shift();
    this.redoStack = [];
    fn(this.project);
    this.changed();
  }

  /** Replaces the project wholesale (after an import), keeping undo. */
  replace(label: string, project: Project) {
    this.edit(label, () => {});
    this.project = project;
    this.changed();
  }

  undo() {
    const e = this.undoStack.pop();
    if (!e) return;
    this.redoStack.push({ label: e.label, json: JSON.stringify(this.snapshot) });
    this.project = JSON.parse(e.json);
    this.changed();
  }

  redo() {
    const e = this.redoStack.pop();
    if (!e) return;
    this.undoStack.push({ label: e.label, json: JSON.stringify(this.snapshot) });
    this.project = JSON.parse(e.json);
    this.changed();
  }

  get undoLabel() {
    return this.undoStack.at(-1)?.label;
  }

  changed() {
    this.dirty = JSON.stringify(this.snapshot) !== this.saved;
    this.canUndo = this.undoStack.length > 0;
    this.canRedo = this.redoStack.length > 0;
    app.projectChanged(this);
  }

  /** Track index whose program area contains the frame, or the nearest before it. */
  trackAt(frame: number): number {
    const t = this.project.tracks;
    let i = -1;
    for (let k = 0; k < t.length; k++) if ((t[k].pregap ?? t[k].start) <= frame) i = k;
    return i;
  }

  trackEnd(i: number): number {
    const t = this.project.tracks;
    if (i + 1 < t.length) return t[i + 1].pregap ?? t[i + 1].start;
    return this.project.end;
  }

  get discCount(): number {
    return discFirsts(this.project).length;
  }

  discAlbum(k: number): Album {
    return discAlbum(this.project, k);
  }

  /** CD index holding track i. */
  discOf(i: number): number {
    return discFirsts(this.project).filter((f) => f <= i).length - 1;
  }

  /** Track range [first, end) of CD k. */
  discTracks(k: number): [number, number] {
    const f = discFirsts(this.project);
    return [f[k], f[k + 1] ?? this.project.tracks.length];
  }

  /** Timeline frame of CD k's 00:00:00: its first track's index 00. */
  discStart(k: number): number {
    if (k === 0) return 0;
    const t = this.project.tracks[discFirsts(this.project)[k]];
    return t.pregap != null && t.pregap <= t.start ? t.pregap : t.start;
  }

  /** Timeline frame of CD k's lead-out. */
  discEnd(k: number): number {
    return k + 1 < this.discCount ? this.discStart(k + 1) : this.project.end;
  }

  /** Track number as players show it: counted from 1 on each CD. */
  trackNo(i: number): number {
    return i - this.discTracks(this.discOf(i))[0] + 1;
  }

  isDiscFirst(i: number): boolean {
    return i === 0 || !!this.project.tracks[i]?.new_disc;
  }

  /** Where an issue applies, for lists: "Disc", "Track 3", or with several CDs "CD 2, track 3". */
  issueWhere(i: Issue): string {
    const multi = this.discCount > 1;
    if (i.track == null) return multi ? `CD ${(i.disc ?? 0) + 1}` : "Disc";
    return multi ? `CD ${this.discOf(i.track) + 1}, track ${this.trackNo(i.track)}` : `Track ${i.track + 1}`;
  }

  /** The issue's message without the CD prefix that issueWhere already shows. */
  issueText(i: Issue): string {
    return i.message.replace(/^CD \d+: /, "");
  }

  /** Makes track i the first track of a new CD; the engine moves it later if its pause is under 2 seconds. */
  async startDisc(i: number) {
    const p = await api.startDisc(this.snapshot, i);
    this.replace("Start a new CD", p);
  }

  /** Joins CD k with the CD before it. */
  joinDisc(k: number) {
    const first = discFirsts(this.project)[k];
    if (k > 0 && first != null) this.edit("Join CDs", (p) => (p.tracks[first].new_disc = null));
  }

  /** Every marker position in frames, sorted. */
  markers(): number[] {
    const out: number[] = [];
    for (const t of this.project.tracks) {
      if (t.pregap != null) out.push(t.pregap);
      out.push(t.start, ...t.indexes);
    }
    out.push(this.project.end);
    return out.sort((a, b) => a - b);
  }

  get maxFrames() {
    const s = this.project.settings;
    return (s.max_minutes * 60 + s.max_seconds) * 75;
  }

  /** Column definitions in the project's display order. */
  get columnOrder() {
    return orderColumns(this.project.settings.column_order);
  }

  /** Track table columns: the project's choice, falling back to the app's defaults for new columns. */
  get columns(): Record<string, boolean> {
    return { ...defaultColumns(), ...app.settings.projectDefaults.columns, ...this.project.settings.columns };
  }

  get importOptions(): ImportOptions {
    return importOptions(this.project.settings);
  }

  /** Sets the pause (pregap) before track i in frames; 0 removes it. Track 1's pause is the gap before its start;
   * a later CD's first track keeps its pause, which is where that CD begins. */
  setPause(i: number, f: number) {
    this.edit("Edit pause", (p) => {
      const tr = p.tracks[i];
      if (i === 0) {
        tr.pregap = 0;
        tr.start = Math.max(1, f);
      } else if (f === 0 && !tr.new_disc) {
        tr.pregap = null;
      } else {
        const prevEnd = Math.max(p.tracks[i - 1].start, ...p.tracks[i - 1].indexes) + 1;
        tr.pregap = Math.max(prevEnd, tr.start - f);
      }
    });
  }

  /** Sets or removes the cover picture of CD k. */
  setCover(path: string | null, k = 0) {
    if (discAlbum(this.project, k).cover !== path) this.edit(path ? "Cover picture" : "Remove cover", (p) => (discAlbum(p, k).cover = path));
  }

  /** The CD whose details are shown, or CD 1. */
  get albumDisc(): number {
    return this.selection.kind === "album" ? Math.min(this.selection.disc ?? 0, this.discCount - 1) : 0;
  }

  /** Moves the CD-Text fields and ISRC of the selected rows by one track. */
  shiftText(rows: number[], by: -1 | 1, keys: TextKey[]) {
    const t = this.project.tracks;
    const sorted = [...rows].sort((a, b) => (by > 0 ? b - a : a - b));
    if (sorted.some((r) => r + by < 0 || r + by >= t.length)) return;
    this.edit("Shift CD-Text and ISRC", (p) => {
      for (const r of sorted) {
        for (const k of keys) {
          p.tracks[r + by].text[k] = p.tracks[r].text[k];
          p.tracks[r].text[k] = "";
        }
        p.tracks[r + by].isrc = p.tracks[r].isrc;
        p.tracks[r].isrc = "";
      }
    });
    this.rows = rows.map((r) => r + by);
  }
}

export interface Progress {
  label: string;
  fraction: number;
}

export interface Notice {
  kind: "info" | "error" | "ok";
  text: string;
  id: number;
}

class App {
  settings = $state<Settings>(defaultSettings());
  docs = $state<Doc[]>([]);
  active = $state(0);
  progress = $state<Progress | null>(null);
  notices = $state<Notice[]>([]);
  meters = $state<Meters | null>(null);
  playing = $state(false);
  dialog = $state<string | null>(null);
  /** Tracks the export dialog is limited to, or null for all of them. */
  exportOnly = $state<number[] | null>(null);
  /** The fade being edited in the fade editor. */
  fades = $state<{ clip: number; side: "in" | "out" } | null>(null);
  /** Rewrites the project on its way to the player while a fade is auditioned; never saved or undone. */
  audition: ((p: Project) => Project) | null = null;
  choice = $state<Choice | null>(null);
  /** A newer release found at launch, shown by the update dialog. */
  update = $state<UpdateCheck | null>(null);
  systemDark = $state(true);
  private answered: ((a: Answer | null) => void) | undefined;
  private pushTimer: ReturnType<typeof setTimeout> | undefined;
  private validateTimer: ReturnType<typeof setTimeout> | undefined;
  private noticeId = 0;
  /** Where the last playback started, for Stop to return to. */
  private playStart: number | null = null;

  get doc(): Doc | undefined {
    return this.docs[this.active];
  }

  get theme(): "dark" | "light" {
    if (this.settings.theme === "system") return this.systemDark ? "dark" : "light";
    return this.settings.theme;
  }

  async init() {
    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    this.systemDark = mq.matches;
    mq.addEventListener("change", (e) => (this.systemDark = e.matches));
    const saved = (await api.settingsLoad().catch(() => null)) as Partial<Settings> | null;
    if (saved && typeof saved === "object") {
      const d = defaultSettings();
      this.settings = {
        ...d,
        ...saved,
        import: { ...d.import, ...(saved.import ?? {}) },
        projectDefaults: { ...d.projectDefaults, ...legacyDefaults(saved), ...(saved.projectDefaults ?? {}) },
        keys: { ...d.keys, ...(saved.keys ?? {}) },
        meters: { ...d.meters, ...(saved.meters ?? {}) },
      };
    }
    await listen<Progress>("progress", (e) => {
      this.progress = e.payload.fraction >= 1 ? null : e.payload;
    });
    await listen<Meters>("meters", (e) => {
      this.meters = e.payload;
      // A reading sent before a stop reached the engine must not move the playhead after it.
      const was = this.playing;
      this.playing = e.payload.playing;
      const d = this.doc;
      if (d && e.payload.playing && was) d.playhead = e.payload.position;
    });
    api.setVolume(10 ** (this.settings.volumeDb / 20));
    api.setMeterReset(!this.settings.meters.keepIntegrated);
    if (this.settings.device) api.setDevice(this.settings.device);
    this.applyOutput();
    api.setRecent(this.settings.recent).catch(() => {});
    if (this.settings.checkUpdatesAtLaunch)
      api
        .checkUpdates()
        .then((r) => {
          if (!r.newer || this.dialog) return;
          this.update = r;
          this.dialog = "updates";
        })
        .catch(() => {});
    this.newDoc();
  }

  /** Records which saved projects are open, so they come back on the next start. */
  rememberSession() {
    this.settings.session = this.docs.map((d) => d.path).filter((p): p is string => !!p);
    this.saveSettings();
  }

  saveSettings() {
    api.settingsSave($state.snapshot(this.settings)).catch((e) => this.notify("error", String(e)));
  }

  resetSettings() {
    const { recent, session } = this.settings;
    this.settings = { ...defaultSettings(), recent, session };
    this.saveSettings();
    api.setVolume(1);
    api.setDevice(null);
    this.applyOutput();
    api.setMeterReset(true);
  }

  applyOutput() {
    api.setOutput(this.settings.outputRate === "device", this.settings.bufferSize).catch((e) => this.notify("error", String(e)));
  }

  /** Asks a question with several answers; null when it is dismissed. */
  choose(c: Choice): Promise<Answer | null> {
    this.answered?.(null);
    this.choice = c;
    return new Promise((resolve) => (this.answered = resolve));
  }

  answer(a: Answer | null) {
    this.choice = null;
    const done = this.answered;
    this.answered = undefined;
    done?.(a);
  }

  /** Changes a project's sample rate, converting its audio, as one undoable step. */
  async setProjectRate(d: Doc, rate: number): Promise<boolean> {
    if (d.project.settings.sample_rate === rate) return true;
    try {
      const p = await api.setProjectRate(d.snapshot, rate);
      d.replace("Project sample rate", p);
      return true;
    } catch (e) {
      this.notify("error", `Could not change the sample rate: ${e}`);
      return false;
    }
  }

  newDoc(project?: Project, path: string | null = null) {
    const d = new Doc(project, path);
    if (!path) {
      // Audio brought in from a DDP image or cue sheet was prepared at the project's own rate.
      const rate = project?.settings.sample_rate;
      d.project.settings = structuredClone($state.snapshot(this.settings.projectDefaults));
      if (rate) d.project.settings.sample_rate = rate;
      if (!project) {
        d.project.album.language = d.project.settings.cdtext_language ?? 9;
        d.project.album.charset = d.project.settings.cdtext_charset ?? "latin1";
      }
    }
    this.docs.push(d);
    this.active = this.docs.length - 1;
    d.markSaved();
    this.projectChanged(d, true);
    return d;
  }

  closeDoc(i: number) {
    this.docs.splice(i, 1);
    if (this.docs.length === 0) this.newDoc();
    this.active = Math.min(this.active, this.docs.length - 1);
    this.activate(this.active);
  }

  activate(i: number) {
    this.stop();
    this.active = i;
    const d = this.doc;
    if (d) this.projectChanged(d, true);
  }

  projectChanged(d: Doc, now = false) {
    if (d !== this.doc) return;
    clearTimeout(this.pushTimer);
    clearTimeout(this.validateTimer);
    if (now) this.push(d);
    else this.pushTimer = setTimeout(() => this.push(d), 60);
    this.validateTimer = setTimeout(
      () =>
        api
          .validate(d.snapshot, d.maxFrames)
          .then((i) => (d.issues = i))
          .catch(() => {}),
      now ? 0 : 200,
    );
  }

  /** Sends the project to the player, as the audition hears it if one is running. */
  push(d: Doc): Promise<void> {
    const p = this.audition ? this.audition(d.snapshot) : d.snapshot;
    return api.setProject(p).catch((e) => this.notify("error", String(e)));
  }

  editFades(clip: number, side: "in" | "out") {
    this.fades = { clip, side };
    this.dialog = "fades";
  }

  notify(kind: Notice["kind"], text: string) {
    const id = ++this.noticeId;
    this.notices.push({ kind, text, id });
    setTimeout(() => (this.notices = this.notices.filter((n) => n.id !== id)), kind === "error" ? 9000 : 4000);
  }

  play(from?: number, stopAt: number | null = null) {
    const d = this.doc;
    if (!d) return;
    const start = from ?? d.playhead;
    this.playStart = start;
    api.setLoop(d.cycle && d.loop ? d.loop : null);
    api.play(start, stopAt);
    this.playing = true;
  }

  stop() {
    api.stop();
    this.playing = false;
  }

  /** Stops, and with the setting on goes back to where playback started. */
  stopPlayback() {
    this.stop();
    const d = this.doc;
    if (d && this.settings.returnOnStop && this.playStart != null) {
      d.playhead = this.playStart;
      api.seek(this.playStart);
    }
  }

  toggleCycle() {
    const d = this.doc;
    if (!d) return;
    d.cycle = !d.cycle;
    if (d.cycle && !d.loop && this.settings.autoCycle) {
      const at = d.playhead;
      d.loop = [roundToFrame(Math.max(0, at - this.settings.autoCycleBefore * RATE)), roundToFrame(at + this.settings.autoCycleAfter * RATE)];
    }
    if (this.playing) api.setLoop(d.cycle && d.loop ? d.loop : null);
  }

  toggle() {
    if (this.playing) this.stop();
    else this.play();
  }

  seek(samples: number) {
    const d = this.doc;
    if (!d) return;
    d.playhead = Math.max(0, Math.round(samples));
    if (this.playing) api.seek(d.playhead);
  }

  /** Called once the DDP image of CD k (the first written) is on disk. */
  ddpWritten(k: number) {
    const d = this.doc;
    if (!d || !this.settings.playAfterWrite) return;
    const from = d.discStart(Math.min(k, d.discCount - 1)) * SPF;
    d.playhead = from;
    this.play(from);
  }

  /** Plays the seconds before and after index 01 of the given track. */
  previewTransition(track: number) {
    const d = this.doc;
    if (!d || track <= 0) return;
    const t = d.project.tracks[track];
    const before = (this.settings.transitionCountPause ? (t.pregap ?? t.start) : t.start) * SPF;
    const from = Math.max(0, before - this.settings.transitionPre * RATE);
    d.playhead = from;
    this.play(from, t.start * SPF + this.settings.transitionPost * RATE);
  }
}

export const app = new App();
