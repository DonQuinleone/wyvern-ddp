# App settings and project settings

Wyvern DDP keeps two kinds of settings apart.

- App settings belong to you and apply to every project. Open them from Wyvern DDP, Settings (Cmd comma), or the gear button.
- Project settings are saved inside the project file. Open them from File, Project Settings (Cmd Alt comma). Changes can be undone.

## App settings

| Tab | Contents |
| --- | --- |
| General | Appearance (dark, light, or match the system), time display (CD time or clock time), show the time left on the CD, show the time left in the track, snap to CD frames, snap to edges, ripple, reopen projects at launch, check for updates at launch |
| Adding audio | Ask for file order on import, file names as titles, remove leading numbers, underscores to spaces, capitalise each word, markers in WAV and AIFF files, mono files |
| Playback | Output device, sample rate, buffer size, transition preview before and after seconds and whether to count the pause, follow playback, return to where playback started when stopping, meters, cycle around the playhead and its seconds before and after |
| DDP and PQ sheet | Verify after writing, PQ sheet after writing, ZIP after writing, start playback after writing, prepared by, logo and logo height |
| Shortcuts | Single-key shortcuts. Click one, then press the new key. |
| New projects | The project settings that new projects start with, including the CD-Text language and character set |

The Playback tab's output settings work like this:

- Sample rate is the project rate when the device can play it, or the device's own rate.
- Buffer size is the device's default, or from 64 to 4096 frames. Smaller buffers respond sooner but may crackle. A size the device refuses falls back to its default.

Reset to defaults puts every app setting back after asking.

Wyvern DDP checks for updates only if you turn it on or choose Help, Check for Updates. Only the app version is sent.

## Project settings

| Tab | Contents |
| --- | --- |
| Disc | Sample rate, maximum disc length |
| Adding audio | Pause between tracks, markers before and after audio, disc end spacing, one lane per file |
| DDP and PQ sheet | Checksum file name, UPC/EAN on every PQ entry, dither for the 16-bit DDP render, PQ sheet notes, PQ sheet file name |
| Track table | Columns shown and their order |

Use app defaults replaces the project's settings with those from Settings, New projects. Make these the defaults copies the project's settings into them.
