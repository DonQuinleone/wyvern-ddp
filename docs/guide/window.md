# The window

From top to bottom: top bar, disc strip, timeline and toolbar, track table, side panel (meters and inspector) and status bar. Drag the bar between the timeline and the table to resize them.

## Top bar and transport

The top bar holds the project tabs, transport, clock, a monitor volume slider (-60 to 0 dB, playback only) and buttons for light or dark and **Wyvern DDP > Settings**. Playback keys are in [Keyboard shortcuts](./shortcuts#playback).

<Shot name="topbar" wide alt="The top bar: project tab, transport, clock, volume and settings" />

- **Previous marker** and **Next marker** jump between track starts, pause starts, indexes and the disc end.
- **Stop** has no key until you set one in **Settings > Shortcuts**. **Settings > Playback > Return to where playback started when stopping** moves the playhead back.
- **Cycle** loops the range dragged on the ruler. With no range, **Settings > Playback > With no range set on the ruler, cycle around the playhead** loops 5 s either side of the playhead.
- **Preview transition** plays 5 s either side of the selected track's start (not track 1), set in **Settings > Playback**. Times run from index 01, or from the start of the pause if **Count the pause in the times** is on.
- **Clock:** click it, away from the figures, to switch between CD time (minutes:seconds:frames) and clock time (h:mm:ss.ms). Click the main time for time into the CD or left on it, and the track time for time into or left in the track. **Settings > General** sets the defaults.

## Disc strip

The disc as a bar, one block per track, with shaded pauses and marks at 74 and 80 minutes and your maximum length. The figures show programme length against the maximum (red when exceeded) and the track count. Click the bar to jump there.

## Timeline

Clips sit on lanes under a ruler and marker strip; right-click for context menus. The toolbar toggles **Snap**, **Ripple** and **Follow** (scroll during playback). Cmd scroll zooms, Shift scroll moves sideways, Alt scroll changes waveform height, and the **M** button at the end of a lane mutes it. See [Editing clips and lanes](./editing), [Tracks](./tracks), [Indexes and pauses](./indexes-and-pauses) and [Fades and the fade editor](./fades).

<Shot name="timeline" wide alt="The timeline with five clips, track markers, pauses and the disc end" />

## Track table

One row per track. The first row of each CD, marked CD, holds the album title, album performer and UPC/EAN (in the ISRC column, so keep it visible). See [CD-Text, ISRC and UPC/EAN](./cd-text).

<Shot name="table" wide alt="The track table with the CD row, five tracks, ISRCs and flags" />

- Enter commits a cell and Escape reverts it. Up and Down move to the same cell in the next or previous row.
- Click a track number to select it; Shift-click selects a range, Cmd-click adds a row. A dot on the number marks a warning or error; hover to read it.
- Times are CD times, counted from the start of that CD. Index rows sit under their track, numbered from 02.
- **Flags** has **Copy** and **Emph**, and **Hidden** on track 1 when hidden audio is on.
- Each CD ends with an **End** row: the disc end on the last CD, otherwise the start of the next CD's pause, which stays at least 2 seconds before that CD's first track and after its own last marker.
- Right-click a row for track actions, or the header to choose columns (also **File > Project Settings > Track table**). Songwriter, composer, arranger and message are hidden by default. **Copy column** copies a column as tab-separated lines.

The inspector shows the selected clip, track or CD (select a CD with its chip in the table).

## Meters

Peak bars (the hold marker turns red above -0.1 dBFS), momentary and short-term loudness on an EBU R128 scale with a mark at -23 LUFS, readouts for integrated loudness (LUFS), loudness range (LU), maximum true peak (dBTP), sample peak (dBFS) and stereo correlation, and a goniometer. True peak above -1 dBTP and negative correlation are highlighted. **Reset meters** clears holds and maximums.

<Shot name="meters" only="dark" alt="The meters during playback: peak bars, loudness, readouts and goniometer" />

Readings cover only what has played since playback started; for the whole disc use [Find peaks](./analysis#find-peaks). **Wyvern DDP > Settings > Playback > Meters** sets which meters show, the peak hold (0.5 to 30 s, default 2 s), the scale (EBU +9: -41 to -14 LUFS, or EBU +18: -59 to -5 LUFS, the default) and whether integrated loudness keeps running across stops (off by default; turn it on to measure a whole disc over several passes, then **Reset meters** to restart).

## Status bar

The left side shows "Add audio to start", the number of errors that stop the DDP export, or "Ready for DDP" with the warning count. Click it for the list and click an item to select its track and move the playhead there. See [Troubleshooting](./troubleshooting). The right side shows the last undoable action and the format, "44.1 kHz, 16-bit stereo", or the project rate and "44.1 kHz DDP" when they differ.
