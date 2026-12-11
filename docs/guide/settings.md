# App settings and project settings

App settings belong to you and apply to every project: open them with **Wyvern DDP > Settings** (Cmd comma) or the gear button. Project settings are saved in the project file and can be undone: open them with **File > Project Settings** (Cmd Alt comma).

## App settings

| Tab | Contents |
| --- | --- |
| **General** | Appearance, time display, time left on the CD and in the track, snap to CD frames and edges, ripple, reopen projects, check for updates |
| **Adding audio** | File order prompt, file names as titles (clean-up options), markers in WAV and AIFF files, mono files |
| **Playback** | Output device, sample rate, buffer size, transition preview, follow, return on stop, meters, cycle around the playhead |
| **DDP and PQ sheet** | Verify, PQ sheet, ZIP and playback after writing; prepared by; logo |
| **Shortcuts** | Single-key shortcuts: click one, then press the new key |
| **New projects** | The project settings new projects start with, including CD-Text language and character set |

<Shot name="settings" alt="App settings, General tab" />

**Playback** buffer size is the device default or 64 to 4096 frames; smaller responds sooner but may crackle, and a size the device refuses falls back to its default. Sample rate is explained in [Sample rates](./sample-rates).

**Reset to defaults** restores every app setting, after asking.

Updates are checked only if you turn that on or choose **Help > Check for Updates**. Only the app version is sent.

## Project settings

| Tab | Contents |
| --- | --- |
| **Disc** | Sample rate, maximum disc length |
| **Adding audio** | Pause between tracks, markers before and after audio, disc end spacing, one lane per file. See [Getting started](./getting-started#adding-files). |
| **DDP and PQ sheet** | Checksum file name, UPC/EAN on every PQ entry, dither for the 16-bit DDP render, PQ sheet notes, PQ sheet file name |
| **Track table** | Columns shown and their order |

<Shot name="project-settings" alt="Project settings, Disc tab" />

**Use app defaults** replaces the project's settings with those in **New projects**. **Make these the defaults** copies them the other way.
