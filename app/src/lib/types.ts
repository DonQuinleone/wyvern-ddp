export interface TextFields {
  title: string;
  performer: string;
  songwriter: string;
  composer: string;
  arranger: string;
  message: string;
}
export type TextKey = keyof TextFields;
export const TEXT_KEYS: TextKey[] = ["title", "performer", "songwriter", "composer", "arranger", "message"];

export interface Genre {
  code: number;
  text: string;
}

export type Charset = "latin1" | "ms-jis";

/** Codes from the CD-Text language table (EBU Tech 3258). */
export const CDTEXT_LANGUAGES: { code: number; name: string }[] = [
  { code: 0x09, name: "English" },
  { code: 0x08, name: "German" },
  { code: 0x0a, name: "Spanish" },
  { code: 0x0f, name: "French" },
  { code: 0x15, name: "Italian" },
  { code: 0x1d, name: "Dutch" },
  { code: 0x28, name: "Swedish" },
  { code: 0x69, name: "Japanese" },
];

export interface Album {
  text: TextFields;
  upc: string;
  genre: Genre | null;
  language: number;
  charset: Charset;
  master_id: string;
  cover: string | null;
  year: string;
  /** File tags every track takes unless it sets its own. */
  tags?: FileTags;
}

/** Text written only into the tags of exported files, never onto the disc. */
export interface FileTags {
  subtitle: string;
  conductor: string;
  remixer: string;
  lyricist: string;
  publisher: string;
  copyright: string;
  mood: string;
  content_group: string;
  bpm: string;
  key: string;
  language: string;
  lyrics: string;
  original_artist: string;
  original_album: string;
  original_lyricist: string;
  original_year: string;
}

export const TAG_FIELDS: { key: keyof FileTags; label: string; placeholder?: string }[] = [
  { key: "subtitle", label: "Subtitle" },
  { key: "conductor", label: "Conductor" },
  { key: "remixer", label: "Remixer" },
  { key: "lyricist", label: "Lyricist" },
  { key: "publisher", label: "Publisher" },
  { key: "copyright", label: "Copyright" },
  { key: "mood", label: "Mood" },
  { key: "content_group", label: "Content group" },
  { key: "bpm", label: "Tempo (BPM)" },
  { key: "key", label: "Key", placeholder: "Am" },
  { key: "language", label: "Language", placeholder: "eng" },
  { key: "original_artist", label: "Original artist" },
  { key: "original_album", label: "Original album" },
  { key: "original_lyricist", label: "Original lyricist" },
  { key: "original_year", label: "Original year" },
  { key: "lyrics", label: "Lyrics" },
];

export const emptyTags = (): FileTags =>
  Object.fromEntries(TAG_FIELDS.map((f) => [f.key, ""])) as unknown as FileTags;

export type ChannelMap = "both" | "left" | "right";

export interface SourceInfo {
  format: string;
  sample_rate: number;
  channels: number;
  bits: number;
  float: boolean;
  frames: number;
}

export interface Source {
  id: number;
  path: string;
  info: SourceInfo;
  converted: string | null;
  length: number;
  channel_map: ChannelMap;
  raw_offset: number | null;
  /** Right channel of a pair of mono files; `path` holds the left. */
  right?: string | null;
}

export interface Lane {
  id: number;
  name: string;
  muted: boolean;
}

export type FadeCurve =
  | "linear"
  | "equal-power"
  | "exponential"
  | "logarithmic"
  | "s-curve"
  | "cosine"
  | "exponential-steep"
  | "logarithmic-steep"
  | "custom";
export interface Fade {
  length: number;
  curve: FadeCurve;
  /** Inner points of a custom curve as [time, gain] in 0..1, time from the silent end. */
  points?: [number, number][];
}

export interface Clip {
  id: number;
  source: number;
  lane: number;
  name: string;
  position: number;
  offset: number;
  length: number;
  gain_db: number;
  fade_in: Fade;
  fade_out: Fade;
  muted: boolean;
}

export interface Track {
  id: number;
  pregap: number | null;
  start: number;
  indexes: number[];
  text: TextFields;
  isrc: string;
  copy_permitted: boolean;
  pre_emphasis: boolean;
  /** Set when the track starts another CD: that CD's album data. */
  new_disc?: Album | null;
  /** Audio before index 01 of a CD's first track is a deliberate hidden track. */
  hidden_audio?: boolean;
  tags?: FileTags;
}

export interface ProjectSettings {
  sample_rate: number;
  max_minutes: number;
  max_seconds: number;
  pause_frames: number;
  before_first_track: number;
  before_track: number;
  after_track: number;
  after_last_track: number;
  new_lane_per_file: boolean;
  checksum_file: string;
  upc_on_every_entry: boolean;
  pq_notes: string;
  /** PQ sheet file name without .pdf; {folder} is the DDP folder's name. */
  pq_sheet_name: string;
  /** TPDF dither in the 44.1 kHz, 16-bit render of the DDP. */
  ddp_dither: boolean;
  /** CD-Text language code and character set a new project starts with. */
  cdtext_language: number;
  cdtext_charset: Charset;
  columns: Record<string, boolean>;
  column_order: string[];
}

/** Rates a project can run at; the DDP is always written at 44.1 kHz. */
export const PROJECT_RATES = [44100, 48000, 88200, 96000, 176400, 192000, 352800, 384000];
export const khz = (rate: number) => `${rate / 1000} kHz`;

export const defaultProjectSettings = (): ProjectSettings => ({
  sample_rate: 44100,
  max_minutes: 79,
  max_seconds: 48,
  pause_frames: 150,
  before_first_track: 32,
  before_track: 15,
  after_track: 3,
  after_last_track: 60,
  new_lane_per_file: false,
  checksum_file: "CHECKSUM.MD5",
  upc_on_every_entry: true,
  pq_notes: "",
  pq_sheet_name: "{folder} PQ sheet",
  ddp_dither: true,
  cdtext_language: 9,
  cdtext_charset: "latin1",
  columns: {},
  column_order: [],
});

export interface Project {
  format: number;
  album: Album;
  sources: Source[];
  lanes: Lane[];
  clips: Clip[];
  tracks: Track[];
  end: number;
  next_id: number;
  settings: ProjectSettings;
}

export interface Issue {
  severity: "info" | "warning" | "error";
  code: string;
  message: string;
  /** Index into the project's tracks. */
  track: number | null;
  /** CD-Text field, such as "title". */
  field: string | null;
  /** Index of the CD. */
  disc: number | null;
}

export interface Finding {
  level: "ok" | "warning" | "error";
  message: string;
}

export interface Verification {
  findings: Finding[];
  ok: boolean;
  project: Project | null;
}

export interface ImportOptions {
  pause_frames: number;
  before_first_track: number;
  before_track: number;
  after_track: number;
  after_last_track: number;
  titles_from_filenames: boolean;
  remove_leading_numbers: boolean;
  underscores_to_spaces: boolean;
  title_case: boolean;
  mono: ChannelMap;
  new_lane_per_file: boolean;
  markers_to_tracks: boolean;
  join_pairs?: boolean;
}

export interface Meters {
  position: number;
  playing: boolean;
  peak: [number, number];
  true_peak: [number, number];
  momentary: number;
  short_term: number;
  integrated: number;
  range: number;
  max_true_peak: number;
  correlation: number;
  scope: number[];
}

export interface PeakHit {
  position: number;
  from: number;
  to: number;
  sample_db: number;
  true_db: number;
}
export interface PeakReport {
  sample_peak_db: number;
  true_peak_db: number;
  hits: PeakHit[];
}
export interface Pause {
  start: number;
  end: number;
}

/** How found pauses become tracks; lengths in samples. */
export interface PauseOptions {
  min_track: number;
  keep_longer_than: number;
  pregap_markers: boolean;
  replace: boolean;
  keep_metadata: boolean;
}

export const emptyText = (): TextFields => ({
  title: "",
  performer: "",
  songwriter: "",
  composer: "",
  arranger: "",
  message: "",
});

export const emptyProject = (): Project => ({
  format: 1,
  album: { text: emptyText(), upc: "", genre: null, language: 9, charset: "latin1", master_id: "", cover: null, year: "" },
  sources: [],
  lanes: [{ id: 1, name: "1", muted: false }],
  clips: [],
  tracks: [],
  end: 150,
  next_id: 2,
  settings: defaultProjectSettings(),
});
