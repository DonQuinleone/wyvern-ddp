import { listen } from "@tauri-apps/api/event";
import { api } from "./api";
import { SPF } from "./time";
import type { ImportOptions, Issue, Meters, Project, TextKey } from "./types";
import { emptyProject } from "./types";

export type Theme = "dark" | "light" | "system";

export interface Settings {
  theme: Theme;
  import: ImportOptions;
  maxMinutes: number;
  maxSeconds: number;
  volumeDb: number;
  device: string | null;
  columns: Record<string, boolean>;
  snapToFrames: boolean;
  snapToEdges: boolean;
  ripple: boolean;
  followPlayhead: boolean;
  transitionPre: number;
  transitionPost: number;
  autoCycle: boolean;
  previewSeconds: number;
  verifyAfterWrite: boolean;
  zipAfterWrite: boolean;
  pqSheetAfterWrite: boolean;
  upcOnEveryEntry: boolean;
  checksumFile: string;
  pqLogo: string | null;
  pqLogoHeight: number;
  pqText: string;
  createdBy: string;
  timeDisplay: "msf" | "clock";
  recent: string[];
  /** Single-key shortcuts: action id to KeyboardEvent.key. */
  keys: Record<string, string>;
  reopen: boolean;
  session: string[];
}

export const KEY_ACTIONS: { id: string; label: string; group: string; key: string }[] = [
  { id: "play", label: "Play or stop", group: "Playback", key: " " },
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
  { id: "delete", label: "Delete the selected clips or track marker", group: "Editing", key: "Delete" },
  { id: "nudge-left", label: "Nudge selected clips one frame earlier", group: "Editing", key: "," },
  { id: "nudge-right", label: "Nudge selected clips one frame later", group: "Editing", key: "." },
  { id: "deselect", label: "Clear the selection", group: "Editing", key: "Escape" },
  { id: "zoom-in", label: "Zoom in", group: "Timeline", key: "=" },
  { id: "zoom-out", label: "Zoom out", group: "Timeline", key: "-" },
  { id: "shortcuts", label: "Show keyboard shortcuts", group: "Timeline", key: "?" },
];

export const keyName = (k: string) =>
  ({ " ": "Space", ArrowLeft: "Left", ArrowRight: "Right", ArrowUp: "Up", ArrowDown: "Down", Escape: "Esc", Enter: "Return" })[k] ??
  (k.length === 1 ? k.toUpperCase() : k);

export const defaultImport = (): ImportOptions => ({
  pause_frames: 150,
  before_first_track: 32,
  before_track: 15,
  after_track: 3,
  after_last_track: 60,
  titles_from_filenames: true,
  remove_leading_numbers: true,
  underscores_to_spaces: true,
  title_case: false,
  mono: "both",
  new_lane_per_file: false,
});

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
  maxMinutes: 79,
  maxSeconds: 48,
  volumeDb: 0,
  device: null,
  columns: Object.fromEntries(
    COLUMNS.map((c) => [c.key, !["songwriter", "composer", "arranger", "message"].includes(c.key)]),
  ),
  snapToFrames: true,
  snapToEdges: true,
  ripple: false,
  followPlayhead: true,
  transitionPre: 5,
  transitionPost: 5,
  autoCycle: false,
  previewSeconds: 10,
  verifyAfterWrite: true,
  zipAfterWrite: false,
  pqSheetAfterWrite: true,
  upcOnEveryEntry: true,
  checksumFile: "CHECKSUM.MD5",
  pqLogo: null,
  pqLogoHeight: 14,
  pqText: "",
  createdBy: "",
  timeDisplay: "msf",
  recent: [],
  keys: Object.fromEntries(KEY_ACTIONS.map((a) => [a.id, a.key])),
  reopen: true,
  session: [],
});

const HISTORY = 200;

export type Selection =
  | { kind: "none" }
  | { kind: "clips"; ids: number[] }
  | { kind: "track"; index: number }
  | { kind: "album" };

export class Doc {
  project = $state<Project>(emptyProject());
  path = $state<string | null>(null);
  dirty = $state(false);
  selection = $state<Selection>({ kind: "none" });
  /** Selected table rows, for multi-row operations. */
  rows = $state<number[]>([]);
  playhead = $state(0);
  view = $state({ start: 0, spp: 2048 });
  loop = $state<[number, number] | null>(null);
  cycle = $state(false);
  issues = $state<Issue[]>([]);
  undoStack: { label: string; json: string }[] = [];
  redoStack: { label: string; json: string }[] = [];
  canUndo = $state(false);
  canRedo = $state(false);
  uid = Math.random().toString(36).slice(2);

  constructor(project?: Project, path: string | null = null) {
    if (project) this.project = project;
    this.path = path;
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
    this.dirty = true;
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
    return (app.settings.maxMinutes * 60 + app.settings.maxSeconds) * 75;
  }

  /** Moves CD-Text fields of the selected rows by one track. */
  shiftText(rows: number[], by: -1 | 1, keys: TextKey[]) {
    const t = this.project.tracks;
    const sorted = [...rows].sort((a, b) => (by > 0 ? b - a : a - b));
    if (sorted.some((r) => r + by < 0 || r + by >= t.length)) return;
    this.edit("Shift CD-Text", (p) => {
      for (const r of sorted) {
        for (const k of keys) {
          p.tracks[r + by].text[k] = p.tracks[r].text[k];
          p.tracks[r].text[k] = "";
        }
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
  systemDark = $state(true);
  private pushTimer: ReturnType<typeof setTimeout> | undefined;
  private validateTimer: ReturnType<typeof setTimeout> | undefined;
  private noticeId = 0;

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
        columns: { ...d.columns, ...(saved.columns ?? {}) },
        keys: { ...d.keys, ...(saved.keys ?? {}) },
      };
    }
    await listen<Progress>("progress", (e) => {
      this.progress = e.payload.fraction >= 1 ? null : e.payload;
    });
    await listen<Meters>("meters", (e) => {
      this.meters = e.payload;
      this.playing = e.payload.playing;
      const d = this.doc;
      if (d && e.payload.playing) d.playhead = e.payload.position;
    });
    api.setVolume(10 ** (this.settings.volumeDb / 20));
    if (this.settings.device) api.setDevice(this.settings.device);
    api.setRecent(this.settings.recent).catch(() => {});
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
  }

  newDoc(project?: Project, path: string | null = null) {
    const d = new Doc(project, path);
    this.docs.push(d);
    this.active = this.docs.length - 1;
    d.dirty = false;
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
    const push = () => api.setProject(d.snapshot).catch((e) => this.notify("error", String(e)));
    if (now) push();
    else this.pushTimer = setTimeout(push, 60);
    this.validateTimer = setTimeout(
      () =>
        api
          .validate(d.snapshot, d.maxFrames)
          .then((i) => (d.issues = i))
          .catch(() => {}),
      now ? 0 : 200,
    );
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
    api.setLoop(d.cycle && d.loop ? d.loop : null);
    api.play(start, stopAt);
    this.playing = true;
  }

  stop() {
    api.stop();
    this.playing = false;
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

  /** Plays the seconds either side of the transition into the given track. */
  previewTransition(track: number) {
    const d = this.doc;
    if (!d || track <= 0) return;
    const t = d.project.tracks[track];
    const at = (t.pregap ?? t.start) * SPF;
    const pre = this.settings.transitionPre * 44100;
    const post = this.settings.transitionPost * 44100;
    const from = Math.max(0, at - pre);
    d.playhead = from;
    this.play(from, at + post);
  }
}

export const app = new App();
