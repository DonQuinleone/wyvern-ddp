import { invoke } from "@tauri-apps/api/core";
import type { ImportOptions, Issue, PeakReport, Pause, PauseOptions, Project, Source, Verification } from "./types";

export interface UpdateCheck {
  current: string;
  latest: string | null;
  newer: boolean;
  url: string;
  problem: string | null;
}

export const api = {
  importAudio: (project: Project, paths: string[], options: ImportOptions) =>
    invoke<Project>("import_audio", { project, paths, options }),
  loadSource: (project: Project, path: string) => invoke<[Project, number]>("load_source", { project, path }),
  probeRates: (paths: string[]) => invoke<(number | null)[]>("probe_rates", { paths }),
  stereoPairs: (paths: string[]) => invoke<[number, number][]>("stereo_pairs", { paths }),
  setProjectRate: (project: Project, rate: number) => invoke<Project>("set_project_rate", { project, rate }),
  checkUpdates: () => invoke<UpdateCheck>("check_updates"),
  openRelease: (url: string) => invoke<void>("open_release", { url }),
  setRecent: (paths: string[]) => invoke<void>("set_recent", { paths }),
  openProject: (path: string) => invoke<Project>("open_project", { path }),
  saveProject: (path: string, project: Project) => invoke<void>("save_project", { path, project }),
  validate: (project: Project, maxFrames: number) =>
    invoke<Issue[]>("validate_project", { project, maxFrames }),
  checkIsrc: (value: string) => invoke<string>("check_isrc", { value }),
  checkUpc: (value: string) => invoke<string>("check_upc", { value }),
  nextIsrc: (value: string, by: number) => invoke<string | null>("next_isrc", { value, by }),
  waveform: (source: Source) => invoke<ArrayBuffer>("waveform", { source }),
  waveDetail: (source: Source, offset: number, length: number, buckets: number) =>
    invoke<ArrayBuffer>("wave_detail", { source, offset, length, buckets }),
  setProject: (project: Project) => invoke<void>("player_set_project", { project }),
  play: (from: number, stopAt: number | null = null) => invoke<void>("player_play", { from, stopAt }),
  stop: () => invoke<void>("player_stop"),
  seek: (position: number) => invoke<void>("player_seek", { position }),
  setLoop: (range: [number, number] | null) => invoke<void>("player_set_loop", { range }),
  setVolume: (gain: number) => invoke<void>("player_set_volume", { gain }),
  resetMeters: () => invoke<void>("player_reset_meters"),
  setMeterReset: (onPlay: boolean) => invoke<void>("player_set_meter_reset", { onPlay }),
  devices: () => invoke<string[]>("player_devices"),
  setDevice: (name: string | null) => invoke<void>("player_set_device", { name }),
  setOutput: (deviceRate: boolean, buffer: number | null) => invoke<void>("player_set_output", { deviceRate, buffer }),
  status: () => invoke<{ position: number; playing: boolean; error: string | null }>("player_status"),
  writeDdp: (
    project: Project,
    disc: number,
    options: { dir: string; checksumFile: string; upcOnEveryEntry: boolean; overwrite: boolean },
  ) => invoke<Verification>("write_ddp", { project, disc, options }),
  startDisc: (project: Project, track: number) => invoke<Project>("start_disc", { project, track }),
  verifyDdp: (dir: string) => invoke<Verification>("verify_ddp", { dir }),
  importDdp: (dir: string) => invoke<Project>("import_ddp", { dir }),
  findPeaks: (project: Project) => invoke<PeakReport>("find_peaks", { project }),
  regionPeak: (project: Project, source: number, offset: number, length: number) =>
    invoke<[number, number]>("region_peak", { project, source, offset, length }),
  detectPauses: (project: Project, thresholdDb: number, minLen: number) =>
    invoke<Pause[]>("detect_pauses", { project, thresholdDb, minLen }),
  selectPauses: (project: Project, pauses: Pause[], options: PauseOptions) =>
    invoke<number[]>("select_pauses", { project, pauses, options }),
  applyPauses: (project: Project, pauses: Pause[], options: PauseOptions) =>
    invoke<Project>("apply_pauses", { project, pauses, options }),
  settingsLoad: () => invoke<unknown>("settings_load"),
  settingsSave: (settings: unknown) => invoke<void>("settings_save", { settings }),
  pathExists: (path: string) => invoke<boolean>("path_exists", { path }),
  dirIsEmpty: (path: string) => invoke<boolean>("dir_is_empty", { path }),
  cancel: () => invoke<void>("cancel_task"),
};
