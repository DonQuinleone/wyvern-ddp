# Getting started

## A first project

1. Choose **File > New Project** (Cmd N). Each project opens in its own tab.
2. Choose **File > Add Audio Files** (Cmd I), press **Add audio files** on the timeline toolbar, or drop files on the window. WAV, AIFF, FLAC, MP3 and Ogg Vorbis are read. Each file becomes a clip and a track titled after the file.
3. Fill in titles, ISRCs and the UPC/EAN in the track table or inspector. See [CD-Text, ISRC and UPC/EAN](./cd-text).
4. Check that the status bar reads "Ready for DDP".
5. Choose **File > Write DDP Image** (Cmd Shift D). See [Writing and verifying a DDP image](./ddp).

A file at a different sample rate from the project prompts you to convert it or adopt its rate; see [Sample rates](./sample-rates).

## Adding files

**Wyvern DDP > Settings > Adding audio** controls title clean-up, asking for file order first, and marker handling.

- **Markers:** a dialog offers a track at each marker in WAV and AIFF files, named after the marker; a marker at a file's very start names that file's track. The default is ask, always or never.
- **Left and right files:** two mono WAV or AIFF files in one folder with the same rate and length, named alike except for a `.L`/`.R`, `_L`/`_R`, `-L`/`-R` or ` L`/` R` ending, can be joined into one stereo clip named "(L+R)". Choose **Keep them separate** for two clips.

**File > Project Settings > Adding audio** sets the spacing of new clips, in CD frames (75 per second). Defaults: pause between tracks 150 (2 s); first track marker before the audio 32; later track markers 15; track end after the audio 3; disc end after the last audio 60; one lane per file off.

## Saving and opening

- **File > Save** (Cmd S) and **Save As** (Cmd Shift S) write a `.wyvern` file that references your audio rather than copying it. **Back Up Project with Audio** copies both into a new folder.
- **File > Open Project** (Cmd O) and **Open Recent** open projects. You can also drop a `.wyvern` file on the window.
- **File > Open DDP Image** checks the image's MD5 checksums, then opens it as a new unsaved project. With no checksum file it opens and says the audio was not checked. If the check fails, choose **Cancel** or **Open anyway**.
- **File > Open Cue Sheet** reads a `.cue` file into a new unsaved project.
- A dot on the tab marks unsaved changes; closing or quitting asks first.
- **Wyvern DDP > Settings > General > Reopen the projects that were open when Wyvern last closed** restores tabs at launch.
- Undo (Cmd Z) and redo (Cmd Shift Z) keep 200 steps per project.
