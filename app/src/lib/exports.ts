import { invoke } from "@tauri-apps/api/core";
import type { Settings } from "./store.svelte";
import type { ImportOptions, Project } from "./types";

export interface AudioExportOptions {
  format: "wav" | "aiff" | "flac";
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
  subfolder_from_album: boolean;
}

export const defaultAudioExport = (): AudioExportOptions => ({
  format: "wav",
  sample_rate: 44100,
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
  wavMarkers: (path: string) => invoke<[number, string][]>("wav_markers", { path }),
};
