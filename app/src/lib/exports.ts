import { invoke } from "@tauri-apps/api/core";
import type { Settings } from "./store.svelte";
import type { ImportOptions, Project } from "./types";

export type AudioFormat = "wav" | "aiff" | "flac" | "mp3" | "ogg";

export interface AudioExportOptions {
  format: AudioFormat;
  /** 0 follows the project rate (for MP3 and Ogg Vorbis, the nearer of 44.1 and 48 kHz). */
  sample_rate: number;
  bit_depth: number;
  dither: boolean;
  include_own_pregap: boolean;
  include_next_pregap: boolean;
  write_riff_info: boolean;
  write_bwf: boolean;
  write_id3: boolean;
  write_vorbis_comments: boolean;
  include_cover: boolean;
  filename_template: string;
  /** What {project} stands for in file names. */
  project_name?: string;
  subfolder_from_album: boolean;
  mp3_vbr: boolean;
  mp3_bitrate: number;
  mp3_quality: number;
  ogg_quality: number;
  /** 0 (fastest) to 8 (smallest). */
  flac_level: number;
  only?: number[];
}

const unsafeName = /[\\/:*?"<>|]+/g;

/** The PQ sheet's file name, from the project's pattern. */
export function pqSheetName(pattern: string, values: { folder: string; album: string; project: string }): string {
  const name = (pattern.trim() || "{folder} PQ sheet").replace(/\{(folder|album|project)\}/g, (_, k: keyof typeof values) => values[k]);
  return `${name.replace(unsafeName, "-").trim() || "PQ sheet"}.pdf`;
}

export const isLossy = (f: AudioFormat) => f === "mp3" || f === "ogg";

/** The rate a file is written at: the chosen one, or the project's. */
export function exportRate(o: AudioExportOptions, projectRate: number): number {
  if (o.sample_rate) return o.sample_rate;
  if (isLossy(o.format)) return projectRate % 48000 === 0 ? 48000 : 44100;
  return projectRate;
}

export const defaultAudioExport = (): AudioExportOptions => ({
  format: "wav",
  sample_rate: 0,
  bit_depth: 16,
  dither: true,
  include_own_pregap: false,
  include_next_pregap: true,
  write_riff_info: true,
  write_bwf: true,
  write_id3: true,
  write_vorbis_comments: true,
  include_cover: true,
  filename_template: "{track:02} {title}",
  subfolder_from_album: false,
  mp3_vbr: true,
  mp3_bitrate: 320,
  mp3_quality: 0,
  ogg_quality: 0.6,
  flac_level: 5,
});

export const exportsApi = {
  pqSheet: (project: Project, disc: number, path: string, s: Settings) =>
    invoke<void>("export_pq_sheet", {
      project,
      disc,
      path,
      options: {
        logo: s.pqLogo,
        logo_height_mm: s.pqLogoHeight,
        custom_text: [s.createdBy && `Prepared by: ${s.createdBy}`, project.settings.pq_notes].filter(Boolean).join("\n"),
      },
    }),
  zip: (dir: string, zipPath: string) => invoke<void>("zip_folder", { dir, zipPath }),
  filename: (project: Project, track: number, options: AudioExportOptions) =>
    invoke<string>("render_filename", { project, track, options }),
  tracks: (project: Project, dir: string, options: AudioExportOptions) =>
    invoke<string[]>("export_tracks", { project, dir, options }),
  disc: (project: Project, disc: number, path: string, options: AudioExportOptions) =>
    invoke<void>("export_whole_disc", { project, disc, path, options }),
  cue: (project: Project, disc: number, cuePath: string, options: AudioExportOptions) =>
    invoke<void>("export_cue", { project, disc, cuePath, options }),
  csv: (project: Project, path: string) => invoke<void>("export_csv", { project, path }),
  backup: (project: Project, name: string, dir: string) => invoke<string>("backup_project", { project, name, dir }),
  importCue: (path: string, options: ImportOptions) => invoke<Project>("import_cue", { path, options }),
  fileMarkers: (path: string) => invoke<[number, string][]>("file_markers", { path }),
};
