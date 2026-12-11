# The window

From top to bottom the window holds the top bar, the disc strip, the timeline with its toolbar, the track table, the side panel with meters and the inspector, and the status bar. Drag the bar between the timeline and the track table to change their heights.

## Top bar and transport

- Project tabs, with a close button on each and a plus button for a new project.
- Previous marker, Play or pause, Stop, Next marker, Cycle and Preview transition buttons.
- The clock. It shows the playhead as CD time (minutes:seconds:frames) or as clock time (h:mm:ss.ms). Click the clock, away from the figures below, to switch between the two. Click the main time to switch between the time into the CD and the time left on it, which shows with a minus sign. Beside it are the current track number, the current index number, and either the time into the track or the time left in it. Click that figure to switch between the two. Settings, General, can set both choices too.
- A monitor volume slider from -60 dB to 0 dB. It affects playback only, never the DDP or exports.
- A button to switch between light and dark, and a button for Settings.

Markers are the track starts, pause starts, indexes and the disc end. Previous and next marker jump between them and select the track you land in.

Play or pause starts and pauses playback, and the playhead stays where playback stops. Stop (Playback, Stop, or the stop button) also stops playback. If Settings, Playback, "Return to where playback started when stopping" is on, Stop puts the playhead back where playback started. Stop has no key until you set one in Settings, Shortcuts.

Cycle loops a range. Drag on the timeline ruler to set the range, then switch Cycle on. If no range is set and Settings, Playback, "With no range set on the ruler, cycle around the playhead" is on, Cycle sets a range around the playhead, 5 s before and 5 s after by default.

Preview transition plays a few seconds before and after the start of the selected track, so you can judge the gap or crossfade. It needs a track other than the first. The seconds before and after are set in Settings, Playback (5 s each by default). Both are measured from index 01. With "Count the pause in the times" on, the time before is measured from the start of the pause instead, so the whole pause plays.

## Disc strip

The strip below the top bar shows the whole disc as a bar, with each track as a coloured block and each pause shaded. Marks show 74 and 80 minutes, and a line shows your maximum disc length. The figures on the right give the programme length against the maximum, and the track count. The length turns red when it passes the maximum. Click the bar to jump there.

## Timeline

The timeline shows clips on lanes, a ruler, a strip of markers and the disc end marker.

- Click a clip to select it. Shift-click or Cmd-click adds clips to the selection. Cmd A selects every clip.
- Drag a clip to move it. Drag its left or right edge to trim it. Drag the fade handles at its top corners to set fades.
- Drag a track marker (the flag) to move the track start. The pause moves with it unless you hold Alt.
- Drag the dashed marker before a track's flag to set its pause. Drag an index marker to move the index. Drag the disc end marker to change the disc length.
- Double-click the marker strip or the ruler to add a track at that point.
- Drag on the ruler to set the cycle range.
- Cmd and scroll zooms around the pointer. Shift and scroll moves sideways. Alt and scroll changes the waveform height.
- The toolbar buttons turn snap, ripple and follow-playback on or off. Snap pulls edits to clip edges, markers and the playhead. Ripple moves the clips after a clip when you move or trim it. Follow scrolls the timeline during playback.
- The M button at the right of each lane mutes it.
- Zoom in, zoom out and zoom to fit are on the toolbar, in View, and on the keyboard. The shorter and taller waveform buttons beside them change the waveform height.
- Each clip has a gain line across its waveform. Drag it up or down to change the clip's gain, from -60 dB to +24 dB. Hold Shift for steps of 0.1 dB. A readout shows the gain while you drag.

Right-click the timeline for context menus on clips, track markers, index markers and empty space.

## Track table

The table lists the tracks, each with its CD-Text, times and flags. The first row of each CD, marked CD, holds the album title, album performer and the UPC/EAN. The UPC/EAN field sits in the ISRC column, so keep that column visible.

- Edit any cell and press Enter to commit it. Escape reverts. Up and Down arrows move to the same cell in the next or previous row.
- Click a track number to select the track. Shift-click selects a range and Cmd-click adds a row.
- Start, Pause and index times are CD times: they count from the start of the CD the track is on.
- Right-click a row for the context menu: play, preview transition, export this track or the selected tracks, fill ISRCs down, copy a CD-Text field to the tracks below, shift CD-Text and ISRC up or down, add an index at the playhead, flags, start or join a CD, and delete track markers.
- Each CD ends with an End row. Edit its time to move the end of the CD. On the last CD this is the disc end. On an earlier CD it moves the start of the next CD's pause, and the end stays at least 2 seconds before that CD's first track and after its own last marker.
- Right-click the header to choose columns. Right-click a column's header to choose Copy column, which copies that column to the clipboard as tab-separated lines with the track numbers, ready to paste into a spreadsheet. File, Project Settings, Track table also sets the columns and their order. Songwriter, composer, arranger and message are hidden by default.
- A small dot on a track number marks a warning or error on that track. Hover over the number to read it.
- Index rows appear under their track, numbered from 02. The x button deletes an index.
- The Flags column has Copy and Emph buttons for each track. A Hidden button shows on track 1 when hidden audio is on.

## Inspector

The side panel below the meters shows details of what is selected.

- A clip: name, gain, mute, fade lengths and curves, buttons to open the fade editor, position, length, source file and format, and the channel map for mono files.
- A track: CD-Text, the pause, the copy and pre-emphasis flags, the hidden audio switch (first track of a CD), and the index 01 time, length and ISRC.
- A CD (select it with the CD chip in the table): CD-Text, genre, language, character set, year, master ID, cover picture. The UPC/EAN is edited in the table.

## Meters

The meters follow playback.

- Left and right sample peak bars, with a peak hold marker. The hold marker turns red above -0.1 dBFS.
- Momentary and short-term loudness bars with values in LUFS, on an EBU R128 scale with a mark at the -23 LUFS target. Both show silence when playback is stopped.
- Integrated loudness in LUFS, loudness range in LU, maximum true peak in dBTP, sample peak in dBFS and stereo correlation. True peak above -1 dBTP and negative correlation are highlighted.
- A goniometer.
- Reset meters clears the holds, the maximum values and the integrated loudness and loudness range.

Settings, Playback, Meters chooses what shows: peak bars, peak hold, EBU R128 loudness, loudness range, goniometer and correlation. It also sets:

- The peak hold time, from 0.5 to 30 s (2 s by default).
- The EBU R128 scale: EBU +9 (-41 to -14 LUFS) or EBU +18 (-59 to -5 LUFS, the default).
- Whether integrated loudness keeps running across stops. Off by default: integrated loudness, loudness range and the maximum true peak start again each time playback starts. Turn it on to measure a whole disc over several passes, and press Reset meters to start again.

The readings cover what has played since playback started, or since the last reset when integrated loudness keeps running, not the whole disc. Use Edit, Find Peaks to scan the whole disc.

## Status bar

The left side shows the state of the disc check: "Add audio to start", the number of problems that stop the DDP export, or "Ready for DDP", with the number of warnings. Click it to open the list. Click an item to select the track it concerns and move the playhead there. Items are marked Error, Warning or Note.

The right side shows the last undoable action and the format: "44.1 kHz, 16-bit stereo", or the project rate and "44.1 kHz DDP" when the project runs at another rate.
