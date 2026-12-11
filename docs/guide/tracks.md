# Tracks

A track is a start marker with CD-Text, flags and an optional ISRC. Its audio is whatever the clips put between its start and the next track's start.

## Add, move and delete

- **Add:** press M at the playhead, choose **Edit > Split and Start Track**, or double-click the marker strip. Adding audio makes one track per file. A track added before track 1 becomes track 1, and the old track 1 gets the default pause.
- **Move:** drag its flag, or type a Start time in the table. It stays between its neighbours.
- **End:** press E to end the track at the playhead; the next track's pause starts there. On the last track, E moves the disc end.
- **Delete:** press Delete on the marker (the clip stays) or use the context menu. A CD's first track cannot be deleted. A deleted track's start becomes an index of the track before. Deleting a clip also removes its markers; see [Editing clips and lanes](./editing#delete).
- **From file markers:** **Edit > Tracks from Markers in Files** adds a track at each marker in the project's WAV and AIFF files, skipping markers within one second of an existing track.

## Flags

- **Copy** sets the digital copy permitted bit.
- **Emph** sets 50/15 µs pre-emphasis. Set it only if the audio was mastered with emphasis, because players apply de-emphasis.

## Red Book rules

| Rule | Value |
| --- | --- |
| Pause before track 1 | At least 2 seconds; track 1 starts at 00:02:00 or later |
| Minimum track length | 4 seconds |
| Maximum tracks | 99 |
| Maximum indexes | 99 per track (index 00 is the pause, 01 the track start) |
| Disc length | 79:57:74 on standard media; longer needs overlength media |
| Absolute limit | 99:59:74, the largest time the subcode holds |
| DDP audio format | 44.1 kHz, 16-bit, stereo |

Discs longer than your configured maximum (79:48 by default) are also flagged. Set your plant's limit in **File > Project Settings > Disc**.
