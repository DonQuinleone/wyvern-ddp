# Tracks

A track is a start marker with CD-Text, flags and an optional ISRC. Its audio is whatever the clips put between its start and the start of the next track.

- Add a track with the M key, Edit, Split and Start Track, or by double-clicking the marker strip. Adding audio creates one track per file. A track added before track 1 becomes the new track 1, and the old track 1 gets the default pause instead of the pause from 00:00:00.
- Delete a track marker with Delete (the clip stays), or with the context menu. The first track of each CD cannot be deleted. A deleted track's start becomes an index of the track before it. Deleting a clip with Delete also removes its track markers. See [Editing clips and lanes](./editing).
- Move a track by dragging its flag or by typing a new Start time in the table. The start is kept between its neighbours.
- Press E to end the track at the playhead. The next track's pause then starts at that point.
- Select the last track and press E to move the disc end instead.
- Each track has two flags. Copy sets the digital copy permitted (DCP) bit. Emph sets the 50/15 µs pre-emphasis flag. Only set Emph if the audio was mastered with emphasis, because players will apply de-emphasis.
- Edit, Tracks from Markers in Files places a track at each marker stored in the WAV and AIFF files already in the project. Markers within one second of an existing track are skipped.

## Red Book rules that matter

| Rule | Value |
| --- | --- |
| Pause before track 1 | At least 2 seconds. Track 1 must start at 00:02:00 or later. |
| Minimum track length | 4 seconds |
| Maximum number of tracks | 99 |
| Maximum number of indexes | 99 per track (index 00 is the pause, index 01 the track start) |
| Disc length | 79:57:74 on standard media. Longer needs overlength media. |
| Absolute limit | 99:59:74, the largest time the subcode can hold |
| Audio format in the DDP | 44.1 kHz, 16-bit, stereo |

Wyvern DDP also flags discs longer than your configured maximum (79:48 by default). Many plants accept less than the Red Book limit, so set this to what yours accepts in File, Project Settings, Disc.
