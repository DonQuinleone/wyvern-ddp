# Getting started

## A first project

1. Choose File, New Project (Cmd N). Each project opens in its own tab at the top of the window.
2. Choose File, Add Audio Files (Cmd I), press Add audio files on the timeline toolbar, or drop files on the window. Wyvern DDP reads WAV, AIFF, FLAC, MP3 and Ogg Vorbis.
3. If you add several files and Settings, Adding audio, "When adding several files, let me put them in order first" is on, a dialog lets you sort them by name or folder, reverse them or move them one by one. Tracks are laid out in the order you confirm.
4. Each file becomes a clip on the timeline and a track in the track table. The file name becomes the track title. Settings, Adding audio controls how names are cleaned up.
5. Fill in titles, ISRCs and the UPC/EAN in the track table or the inspector.
6. Check the status bar. It must read "Ready for DDP" before you write an image.
7. Choose File, Write DDP Image (Cmd Shift D).

If a file has a different sample rate from the project, a dialog asks whether to convert it or to adopt its rate as the project rate. See [Sample rates](./sample-rates).

If a WAV or AIFF file holds markers, the "Markers in the added files" dialog offers to start a track at each one, named after the marker. A marker at the very start of a file names that file's track. Settings, Adding audio, Markers sets the default to ask, always or never.

## Left and right files

Some recordings arrive as two mono files, one per channel. When the files you add include such pairs, Wyvern offers to join each pair into one stereo clip, named after the files with "(L+R)". A pair is two mono WAV or AIFF files in the same folder, with the same sample rate and length, whose names differ only in a `.L`/`.R`, `_L`/`_R`, `-L`/`-R` or ` L`/` R` ending. Choose Keep them separate to add them as two clips instead.

## Spacing of added audio

New clips are laid out using the spacing in File, Project Settings, Adding audio. The defaults are:

| Setting | Default | Meaning |
| --- | --- | --- |
| Pause between tracks | 150 frames (2 s) | Gap between the end of one clip and the start of the next |
| First track marker before the audio | 32 frames | Track 1 starts this far before its audio |
| Track markers before the audio | 15 frames | Each later track starts this far before its audio |
| Track end after the audio | 3 frames | Space kept after a clip before the pause |
| Disc end after the last audio | 60 frames | The CD end marker follows the last clip by this much |
| Put each file on its own lane | off | Place every file on a new lane |

Times are in CD frames. 75 frames make a second.

## Saving and opening

- File, Save (Cmd S) writes a `.wyvern` project file. The project stores references to your audio files, not copies.
- File, Save As (Cmd Shift S) saves under a new name.
- File, Back Up Project with Audio copies the project and every original audio file into a new folder. Use it to archive or move a disc.
- File, Open Project (Cmd O) and File, Open Recent open projects. You can also drop a `.wyvern` file on the window.
- File, Open DDP Image reads an existing DDP folder into a new unsaved project. It checks the image's MD5 checksums first. If they all match, the image opens and a message says so. If the image has no checksum file, it opens and the message says its audio was not checked. If the check finds problems, the report opens with Cancel and Open anyway, so you choose whether to open a damaged image.
- File, Open Cue Sheet reads a `.cue` file into a new unsaved project.
- A dot beside the tab name, and "(edited)" in the window title, mark unsaved changes. Closing a tab or quitting asks before discarding them.
- If Settings, General, "Reopen the projects that were open when Wyvern last closed" is on, your tabs return at launch.
- Undo (Cmd Z) and redo (Cmd Shift Z) keep the last 200 steps of each project.
