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

export interface Album {
  text: TextFields;
  upc: string;
  genre: Genre | null;
  language: number;
  master_id: string;
  cover: string | null;
}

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
}

export interface Lane {
  id: number;
  name: string;
  muted: boolean;
}

export type FadeCurve = "linear" | "equal-power" | "exponential" | "logarithmic" | "s-curve";
export interface Fade {
  length: number;
  curve: FadeCurve;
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
}

export interface Project {
  format: number;
  album: Album;
  sources: Source[];
  lanes: Lane[];
  clips: Clip[];
  tracks: Track[];
  end: number;
  next_id: number;
}

export interface Issue {
  severity: "warning" | "error";
  code: string;
  message: string;
  track: number | null;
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
  album: { text: emptyText(), upc: "", genre: null, language: 9, master_id: "", cover: null },
  sources: [],
  lanes: [{ id: 1, name: "1", muted: false }],
  clips: [],
  tracks: [],
  end: 150,
  next_id: 2,
});
