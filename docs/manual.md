# Wyvern DDP user manual

Wyvern DDP assembles audio into a Red Book CD master and writes DDP 2.00 images for replication. This manual assumes you know CD mastering: tracks, indexes, pregaps, PQ codes, CD-Text and ISRC. It explains how Wyvern DDP handles them.

Menu names are written as File, Save. Shortcuts are written for macOS. On other systems, read Cmd as Ctrl.

## Contents

1. [Getting started](#getting-started)
2. [The window](#the-window)
3. [Tracks](#tracks)
4. [Indexes and pauses](#indexes-and-pauses)
5. [Fades and the fade editor](#fades-and-the-fade-editor)
6. [Editing clips and lanes](#editing-clips-and-lanes)
7. [CD-Text, ISRC and UPC/EAN](#cd-text-isrc-and-upcean)
8. [Multi-CD projects](#multi-cd-projects)
9. [Sample rates](#sample-rates)
10. [Analysis tools](#analysis-tools)
11. [Writing and verifying a DDP image](#writing-and-verifying-a-ddp-image)
12. [Exports](#exports)
13. [App settings and project settings](#app-settings-and-project-settings)
14. [Keyboard shortcuts](#keyboard-shortcuts)
15. [Troubleshooting validation messages](#troubleshooting-validation-messages)

## Getting started

### A first project

1. Choose File, New Project (Cmd N). Each project opens in its own tab at the top of the window.
2. Choose File, Add Audio Files (Cmd I), press Add audio files on the timeline toolbar, or drop files on the window. Wyvern DDP reads WAV, AIFF, FLAC, MP3 and Ogg Vorbis.
3. If you add several files and Settings, Adding audio, "When adding several files, let me put them in order first" is on, a dialog lets you sort them by name or folder, reverse them or move them one by one. Tracks are laid out in the order you confirm.
4. Each file becomes a clip on the timeline and a track in the track table. The file name becomes the track title. Settings, Adding audio controls how names are cleaned up.
5. Fill in titles, ISRCs and the UPC/EAN in the track table or the inspector.
6. Check the status bar. It must read "Ready for DDP" before you write an image.
7. Choose File, Write DDP Image (Cmd Shift D).

If a file has a different sample rate from the project, a dialog asks whether to convert it or to adopt its rate as the project rate. See [Sample rates](#sample-rates).

If a WAV or AIFF file holds markers, the "Markers in the added files" dialog offers to start a track at each one, named after the marker. A marker at the very start of a file names that file's track. Settings, Adding audio, Markers sets the default to ask, always or never.

### Left and right files

Some recordings arrive as two mono files, one per channel. When the files you add include such pairs, Wyvern offers to join each pair into one stereo clip, named after the files with "(L+R)". A pair is two mono WAV or AIFF files in the same folder, with the same sample rate and length, whose names differ only in a `.L`/`.R`, `_L`/`_R`, `-L`/`-R` or ` L`/` R` ending. Choose Keep them separate to add them as two clips instead.

### Spacing of added audio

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

### Saving and opening

- File, Save (Cmd S) writes a `.wyvern` project file. The project stores references to your audio files, not copies.
- File, Save As (Cmd Shift S) saves under a new name.
- File, Back Up Project with Audio copies the project and every original audio file into a new folder. Use it to archive or move a disc.
- File, Open Project (Cmd O) and File, Open Recent open projects. You can also drop a `.wyvern` file on the window.
- File, Open DDP Image reads an existing DDP folder into a new unsaved project. It checks the image's MD5 checksums first. If they all match, the image opens and a message says so. If the image has no checksum file, it opens and the message says its audio was not checked. If the check finds problems, the report opens with Cancel and Open anyway, so you choose whether to open a damaged image.
- File, Open Cue Sheet reads a `.cue` file into a new unsaved project.
- A dot beside the tab name, and "(edited)" in the window title, mark unsaved changes. Closing a tab or quitting asks before discarding them.
- If Settings, General, "Reopen the projects that were open when Wyvern last closed" is on, your tabs return at launch.
- Undo (Cmd Z) and redo (Cmd Shift Z) keep the last 200 steps of each project.

## The window

From top to bottom the window holds the top bar, the disc strip, the timeline with its toolbar, the track table, the side panel with meters and the inspector, and the status bar. Drag the bar between the timeline and the track table to change their heights.

### Top bar and transport

- Project tabs, with a close button on each and a plus button for a new project.
- Previous marker, Play or pause, Stop, Next marker, Cycle and Preview transition buttons.
- The clock. It shows the playhead as CD time (minutes:seconds:frames) or as clock time (h:mm:ss.ms). Click the clock, away from the figures below, to switch between the two. Click the main time to switch between the time into the CD and the time left on it, which shows with a minus sign. Beside it are the current track number, the current index number, and either the time into the track or the time left in it. Click that figure to switch between the two. Settings, General, can set both choices too.
- A monitor volume slider from -60 dB to 0 dB. It affects playback only, never the DDP or exports.
- A button to switch between light and dark, and a button for Settings.

Markers are the track starts, pause starts, indexes and the disc end. Previous and next marker jump between them and select the track you land in.

Play or pause starts and pauses playback, and the playhead stays where playback stops. Stop (Playback, Stop, or the stop button) also stops playback. If Settings, Playback, "Return to where playback started when stopping" is on, Stop puts the playhead back where playback started. Stop has no key until you set one in Settings, Shortcuts.

Cycle loops a range. Drag on the timeline ruler to set the range, then switch Cycle on. If no range is set and Settings, Playback, "With no range set on the ruler, cycle around the playhead" is on, Cycle sets a range around the playhead, 5 s before and 5 s after by default.

Preview transition plays a few seconds before and after the start of the selected track, so you can judge the gap or crossfade. It needs a track other than the first. The seconds before and after are set in Settings, Playback (5 s each by default). Both are measured from index 01. With "Count the pause in the times" on, the time before is measured from the start of the pause instead, so the whole pause plays.

### Disc strip

The strip below the top bar shows the whole disc as a bar, with each track as a coloured block and each pause shaded. Marks show 74 and 80 minutes, and a line shows your maximum disc length. The figures on the right give the programme length against the maximum, and the track count. The length turns red when it passes the maximum. Click the bar to jump there.

### Timeline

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

### Track table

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

### Inspector

The side panel below the meters shows details of what is selected.

- A clip: name, gain, mute, fade lengths and curves, buttons to open the fade editor, position, length, source file and format, and the channel map for mono files.
- A track: CD-Text, the pause, the copy and pre-emphasis flags, the hidden audio switch (first track of a CD), and the index 01 time, length and ISRC.
- A CD (select it with the CD chip in the table): CD-Text, genre, language, character set, year, master ID, cover picture. The UPC/EAN is edited in the table.

### Meters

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

### Status bar

The left side shows the state of the disc check: "Add audio to start", the number of problems that stop the DDP export, or "Ready for DDP", with the number of warnings. Click it to open the list. Click an item to select the track it concerns and move the playhead there. Items are marked Error, Warning or Note.

The right side shows the last undoable action and the format: "44.1 kHz, 16-bit stereo", or the project rate and "44.1 kHz DDP" when the project runs at another rate.

## Tracks

A track is a start marker with CD-Text, flags and an optional ISRC. Its audio is whatever the clips put between its start and the start of the next track.

- Add a track with the M key, Edit, Split and Start Track, or by double-clicking the marker strip. Adding audio creates one track per file. A track added before track 1 becomes the new track 1, and the old track 1 gets the default pause instead of the pause from 00:00:00.
- Delete a track marker with Delete (the clip stays), or with the context menu. The first track of each CD cannot be deleted. A deleted track's start becomes an index of the track before it. Deleting a clip with Delete also removes its track markers. See [Editing clips and lanes](#editing-clips-and-lanes).
- Move a track by dragging its flag or by typing a new Start time in the table. The start is kept between its neighbours.
- Press E to end the track at the playhead. The next track's pause then starts at that point.
- Select the last track and press E to move the disc end instead.
- Each track has two flags. Copy sets the digital copy permitted (DCP) bit. Emph sets the 50/15 µs pre-emphasis flag. Only set Emph if the audio was mastered with emphasis, because players will apply de-emphasis.
- Edit, Tracks from Markers in Files places a track at each marker stored in the WAV and AIFF files already in the project. Markers within one second of an existing track are skipped.

### Red Book rules that matter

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

## Indexes and pauses

### Pauses

A pause is the silence or audio before a track's start, shown on players as index 00. Wyvern DDP calls it a pause in the interface and a pregap in validation messages and the PQ data.

- The pause runs from the dashed marker to the track's flag. Drag the dashed marker, type a time in the Pause column, or use the inspector.
- In the inspector, None removes the pause and 2 s sets a two-second pause.
- Track 1's pause is the gap from 00:00:00 to its start. It must be at least 2 seconds.
- A pause may contain audio. That is how a track begins before its index 01, as in a continuous mix.
- The right-click menu on a track marker has Add 2-second pause and Remove pause.

### Indexes

Indexes divide a track into parts that players with index search can reach.

- Press I to add an index at the playhead, or use Add index here on the timeline menu or Add index at playhead in the table.
- Indexes are numbered from 02. Index 01 is the track start.
- Edit an index time in the table, or drag its marker on the timeline.
- Indexes must be in order and must lie inside the track.
- Delete an index with the x button in the table or the context menu on the marker.

### Hidden track before track 1

Audio placed in track 1's pause, before its index 01, is a hidden track. Players start at index 01, so a listener only hears it by rewinding from the start of track 1.

To make one, move track 1's start to where the main programme begins and leave the first 2 seconds of the disc silent. Then select track 1 and turn on Hidden audio before track 1 in the inspector.

- With it on, the check reports the hidden audio as a note.
- With it off, audio before track 1 raises a warning, so you do not leave it there by accident.
- With it on but no audio before index 01, you get a warning.
- Audio inside the first two seconds of the disc raises a separate warning, because most players and drives cannot read it.

## Fades and the fade editor

Every clip has a fade in and a fade out, each with a length and a curve. Set them three ways:

- Drag the fade handles at the top corners of a clip on the timeline.
- Type a length in milliseconds and choose a curve in the inspector.
- Open the fade editor.

### Opening the fade editor

Double-click a fade handle, a clip edge or a fade region. Or right-click a clip and choose Edit fades, or use Edit fade in or Edit fade out in the inspector. The editor opens on the side you chose.

When one clip overlaps or touches the previous clip on the same lane, its fade in and the other clip's fade out form a crossfade. The editor then shows both sides. For a lone fade it shows one.

### Curves

The presets are Linear, Equal power, S-curve, Cosine, Exponential, Exponential steep, Logarithmic and Logarithmic steep. Each preset button shows its shape. Pick one for a side to apply it.

### Drawing a curve

1. Press Draw, or the pen button on the Custom preset, or press D.
2. Click on the curve area to add a point. Drag a point to move it. Double-click a point, or Alt-click it, to remove it.
3. The curve passes smoothly through the points. The ends are fixed at silence and full level.

Choosing a preset after drawing keeps the points in the project. Choosing Custom again brings them back. Drawing from a preset starts from that preset's shape.

### Length and crossfades

- Drag the tab on the ruler to set a fade's length. Or type it in milliseconds or in CD frames.
- Link (the chain button) mirrors one side onto the other, for a symmetric crossfade.
- Overlap sets how far the two clips overlap, using the audio beyond each clip's edge. The music stays where it is on the disc.
- Drag the diamond on the ruler to move the centre of the crossfade. Or use the Centre arrows or the Left and Right keys. Shift moves ten frames at a time. This trades audio between the clips without moving the music.
- The dashed line shows the sum of both sides. Power sum is flat for uncorrelated material. Amplitude sum is flat for identical, in-phase material.
- The readout shows the gain of each side and the sum under the pointer.

### Auditioning

- Play (Space) plays through the fade with pre-roll before it and post-roll after it. Set both in seconds in the editor. They default to 2 s.
- Outgoing only (O) and Incoming only (I) solo one side of a crossfade.
- Bypass fades (B) compares with no fade, or with a straight cut at the centre for a crossfade.
- Loop (L) repeats the audition. Edits are heard on the next pass.
- The audition uses a temporary copy of the project. Your project and its undo history are not touched.

### Closing

Done (Return) keeps your changes. Cancel (Escape) restores the project to how it was when you opened the editor. Changes made in the editor are undoable as normal steps afterwards.

### Editor keys

| Key | Action |
| --- | --- |
| Space | Play or stop the audition |
| O, I | Hear the outgoing or incoming side only |
| B | Bypass fades |
| L | Loop |
| D | Draw mode |
| 1, 2 | Select the outgoing or incoming side |
| = and - | Zoom in and out |
| 0 | Fit the fade |
| Left, Right | Move the crossfade one frame (Shift: ten frames) |
| Return | Done |
| Escape | Cancel |

## Editing clips and lanes

A lane is a track of the timeline. Clips on different lanes play at the same time and are summed. Clips on one lane that overlap crossfade.

### Moving and trimming

- Drag a clip to move it. With several clips selected they move together. Drag vertically to change lane.
- Drag an edge to trim. A trim never goes past the end of the source file.
- Press comma or full stop to nudge the selected clips one frame earlier or later. Hold Shift for one second (75 frames).
- With ripple on, moving or trimming a clip moves the later clips by the same amount.
- With snap on, edits snap to CD frames (Settings, General, "Snap edits to CD frames") and to clip edges, markers and the playhead.

### Splitting

- Edit, Split at Playhead (Alt S, or S) splits the clips under the playhead.
- Edit, Split and Start Track (Ctrl Alt S) splits at the playhead and adds a track there. This is the quick way to cut a continuous recording into tracks.
- Edit, Split at All Track Markers splits the clips at every track marker after the first.

### Deleting

| Action | Result |
| --- | --- |
| Delete | Removes the clips and their track markers |
| Shift Delete | Removes only the clips |
| Alt Delete | Removes the clips and closes the gap |

The context menu on a clip offers the same three choices.

### Gain and mute

- Set clip gain in the inspector, from -60 to +24 dB, or drag the gain line across the clip's waveform. Hold Shift while dragging for steps of 0.1 dB. The clip selection stays as it is.
- Press U to mute or unmute the selected clips. Muted clips and lanes are silent, and a warning reminds you.
- Reset gain on the clip menu returns the selected clips to unity gain. Remove fades takes off their fades. Each is unavailable when there is nothing to reset.
- Normalise sets gain from a measured peak. See [Analysis tools](#analysis-tools).

### Other clip actions

- Copy (Cmd C) and paste (Cmd V) copy clips. They paste at the playhead.
- Move to the lane above or below sends clips to another lane.
- Replace audio file points a clip at a different file.
- Show in Finder opens the folder of the source file.
- Add lane, on the menu for empty space or on a lane's menu, adds a lane. Right-click a lane's M button, or the lane itself, for Mute lane and Remove lane. Remove lane asks first when the lane holds clips, because the clips are deleted with it. The last lane cannot be removed.
- A mono file plays on both sides by default. Change it to left only or right only in the inspector, or set the default in Settings, Adding audio.

### The end marker

The disc end marker sets the end of the last track. Audio after it is cut, and a warning says so. Drag it, press E on the last track, or use Move end of disc here on the timeline menu.

## CD-Text, ISRC and UPC/EAN

### CD-Text

Each CD has album fields and each track has track fields. The fields are title, performer, songwriter, composer, arranger and message. The inspector also has genre (with an optional description), language, character set, year, master ID and cover picture.

- Titles and performers show in the table. Songwriter, composer, arranger and message are available as columns.
- Copy text to the tracks below, and shift CD-Text and ISRC up or down by one track, from the table's context menu. The ISRC moves with the text.
- A warning appears if the album title or any track title is empty.
- Year and cover picture are written into file tags on export. They are not part of CD-Text. The master ID goes into the DDP identifier.
- To set the cover picture, drop a JPEG or PNG on the cover picture area in the inspector, or choose File, Set Cover Picture, or press Choose in the inspector. With several CDs, drop it on the CD you mean.
- The inspector also has File tags, for the extra tags written into exported files. See [Tags](#tags).

### Language and character set

CD-Text has two character sets.

- Latin-1 (ISO 8859-1) is the default. It holds characters 0x20 to 0x7E and 0xA0 to 0xFF.
- Japanese (MS-JIS) is Shift-JIS as used on Japanese CDs. Choosing it changes the language to Japanese if it was English.

In MS-JIS every character takes two bytes. Latin letters and digits are stored as their full-width forms, so the CD-Text space holds about half as many characters. Half-width katakana cannot be used.

A character the set cannot hold turns the field red and raises an error that names the field. Fix it or switch the character set.

The language list holds English, German, Spanish, French, Italian, Dutch, Swedish and Japanese.

New projects start with the language and character set in Settings, New projects, Disc (English and Latin-1 by default). Make these the defaults in Project Settings copies the open project's CD-Text language and character set there too.

### ISRC

- Type an ISRC in the ISRC column. Wyvern DDP removes dashes and spaces and converts it to capitals.
- The format is two letters for the country, three letters or digits for the registrant, two digits for the year, and five digits for the designation.
- Right-click an ISRC cell and choose Fill ISRCs down, counting up. This fills the tracks below by adding one to the designation code each time. It stops with an error if the code would pass 99999.
- Duplicate ISRCs raise a warning.

### UPC/EAN

- Type the UPC/EAN into the album row of the track table. The row is marked CD and the field is in the ISRC column.
- UPC-A (12 digits) and EAN-13 (13 digits) are accepted. A UPC-A is stored as an EAN-13 with a leading zero.
- The check digit is verified. The error message tells you what it should be.
- File, Project Settings, DDP and PQ sheet has Repeat the UPC/EAN on every PQ entry, which is on by default.

## Multi-CD projects

One project can hold several CDs on one timeline. Each is written as its own DDP image.

- Right-click a track and choose Start a new CD here. That track becomes track 1 of a new CD. The new CD starts with a copy of CD 1's details, and you can edit them separately.
- The new CD begins at the track's index 00. That must lie at least 2 seconds before index 01. If it does not, the track and everything after it move later.
- Track numbers and times count from 1 and from 00:00:00 on each CD. The status bar and table prefix them with the CD number.
- Each CD has its own CD-Text, UPC/EAN, language and character set, and its own hidden audio setting.
- Join with the previous CD or Join with the next CD merges CDs again.
- The track that starts a CD cannot be deleted. Join the CD with the previous one first.
- Validation runs on each CD, and each message starts with "CD n:".
- File, Write DDP Image can write one CD or all of them. Folders are named "name CD1", "name CD2" and so on.
- PQ sheets and cue sheet exports ask which CD. Export Tracks numbers tracks from 1 on each CD, so add `{disc}` to the file name template to keep names apart.

## Sample rates

A project runs at 44.1, 48, 88.2, 96, 176.4, 192, 352.8 or 384 kHz. Set it in File, Project Settings, Disc. Positions on the timeline and in the DDP stay on the 1/44100 s grid at every rate.

- Playback and audio exports run at the project rate.
- The DDP image is always 44.1 kHz and 16-bit. A project at a higher rate is resampled, with TPDF dither when the word length is reduced. Audio that is already exact 16-bit at 44.1 kHz is copied bit for bit. Turn off File, Project Settings, DDP and PQ sheet, "Dither the 16-bit render of the DDP" to round to 16 bits without dither.
- Playback uses the output device's rate. Settings, Playback, Sample rate chooses the project rate when the device can play it, or the device's own rate. Wyvern DDP resamples playback when the device runs at another rate.
- Changing the project rate converts the audio already in the project. Wyvern DDP asks before converting.
- When you add a file at another rate, you can use that rate as the project rate (if it is one of the eight), or convert the file to the project rate. Tick Apply to all files in this import to answer once.
- Files are converted when they enter the project. The inspector shows "Converted to ... float" for a converted source.
- MP3 and Ogg Vorbis exports use 44.1 or 48 kHz, whichever is nearer.

## Analysis tools

All are on the Edit menu.

### Find peaks

Edit, Find Peaks scans the whole disc and lists the sample peak and true peak, with the loudest points listed by time. Click a line to move the playhead there. Peaks above -1 dBTP are highlighted. Press Scan again after changing gain.

### Detect pauses

Edit, Detect Pauses finds quiet stretches in the mix. Set a threshold in dBFS (default -60) and a minimum duration in seconds (default 1.5), then press Find pauses. The list shows the start, end and length of each stretch.

The options are:

| Option | Effect |
| --- | --- |
| Shortest track | Default 30 s. A pause that would leave a track shorter than this is ignored. |
| Always split after | Default 5 s. A pause longer than this always starts a track, even if a track would be shorter than the shortest track. |
| Make each pause the next track's pause | On by default. The pause becomes the track's pause (index 00) and the track starts where the audio returns. Off, the track starts the "Track markers before the audio" setting before the audio. |
| Tracks | Add a track at each pause, or replace the track list. |
| Keep the tracks' CD-Text, ISRCs and flags | When replacing. Track n keeps the details of the old track n. |

The list shows each pause, and marks the ones the options ignore. The count above it says how many start a track. Silence before the first audio never starts a track, and when adding, neither does a pause that already holds a track start.

Add tracks adds a track for each pause that counts. Replace the track list removes every track marker and index and makes one track for the audio before the first pause and one after each pause. The disc's own details, such as the UPC/EAN, stay. A project with several CDs can only have tracks added. The settings are remembered for next time. Use it to cut a continuous recording into tracks, then check the results by ear.

### Normalise

Edit, Normalise Selected Clips sets clip gain so the loudest point of each selected clip reaches a target. With no clips selected, it applies to every clip.

- Target defaults to -0.3 dBTP. It can be any value up to 0.
- Measure true peak measures with oversampling. Turn it off to use sample peak (dBFS).
- Each clip on its own gives every clip its own gain, so each reaches the target.
- Together, relative to the files' original levels gives every clip the same gain, set by the loudest file. Differences in the clips' own gain are lost. It needs at least two clips.
- Together, relative to the clips' current levels moves every clip's gain by the same amount, so the loudest clip at its current gain reaches the target and the differences between clips stay. It needs at least two clips.
- It changes gain, not audio. You can see the result in the inspector and undo it.
- Silent clips cannot be normalised.

## Writing and verifying a DDP image

### Before you write

The status bar must show no errors. Warnings do not block the write, but read them. The Write DDP Image dialog lists errors and warnings again and keeps the button disabled while an error remains.

### Writing

Choose File, Write DDP Image (Cmd Shift D), or press Write DDP on the toolbar.

1. Set the folder name. The default is the album title with "DDP" after it.
2. Choose where to save it.
3. Choose which options to use.
4. Press Write DDP image.

If the folder already holds files, Wyvern DDP asks before replacing them.

The folder holds `DDPID`, `DDPMS`, `PQDESCR`, `IMAGE.DAT`, `CDTEXT.BIN` (when CD-Text is present) and a checksum file. The default checksum file is `CHECKSUM.MD5`. Change its name in File, Project Settings, DDP and PQ sheet. The image starts at 00:00:00 and uses 16-bit little-endian stereo PCM in 2352-byte sectors.

The options are:

| Option | Effect |
| --- | --- |
| Save a PQ sheet PDF beside it | Writes "name PQ sheet.pdf" next to the folder |
| Pack it into a ZIP file for upload | Writes "name.zip" next to the folder |
| Read it back and verify the checksums | Opens a report after writing |

If Settings, DDP and PQ sheet, "Start playback from the start of the disc when the image is written" is on, playback starts from the start of the first CD written once the image is on disk.

A multi-CD project writes one folder per CD, each with its own PQ sheet and ZIP if you chose them.

### PQ sheet

The PQ sheet is a printable A4 PDF for the plant. It lists every track and index with times, ISRCs and the UPC/EAN. It carries the notes from Project Settings and a "prepared by" line and logo from Settings, DDP and PQ sheet (the logo height is in millimetres). You can also save one on its own with File, Export PQ Sheet. The file name comes from File, Project Settings, DDP and PQ sheet, PQ sheet file name. The default is "{folder} PQ sheet". {folder} is the name of the DDP folder, and {album} and {project} also work. Characters that file names cannot hold become dashes.

### Verifying

File, Verify DDP Image checks any DDP folder, not only ones you wrote. The report lists:

- the DDP version and media type
- the length of `IMAGE.DAT` against the map in `DDPMS`
- the UPC/EAN and ISRC codes
- the PQ timing rules
- the CD-Text pack checksums
- every MD5 checksum

It also shows the tracks as read back from the image, with start, pause, indexes, ISRC, title and performer. The verdict reads "The image is valid and every checksum matches" when there are no errors. Show in Finder opens the folder.

## Exports

All exports are on the File menu.

| Export | Result |
| --- | --- |
| Export Tracks (Cmd Shift E) | One audio file per track, in WAV, AIFF, FLAC, MP3 or Ogg Vorbis |
| Export Disc as One File | The whole CD (or one CD) as a single file |
| Export Cue Sheet and WAV | A `.cue` file with its audio, in a lossless format only |
| Export PQ Sheet | The PQ sheet as a PDF |
| Export Track List as CSV | One row per marker, with times, codes and every CD-Text field |

Export one track from the track table by right-clicking its row and choosing Export this track, or several by selecting rows first.

### Audio options

- Format: WAV, AIFF or FLAC; also MP3 or Ogg Vorbis for tracks and the disc file. The cue sheet export is lossless only.
- Sample rate: the project rate by default, or another from the list. MP3 and Ogg Vorbis use 44.1 or 48 kHz.
- Bit depth: 16, 24 or 32-bit float. FLAC has no 32-bit option.
- FLAC: compression level from 0 (fastest) to 8 (smallest). The default is 5. Every level is lossless.
- Dither when reducing word length (TPDF). It is off and unavailable at 32-bit float.
- MP3: variable bitrate with a quality from V0 (best) to V9, or constant bitrate from 64 to 320 kbit/s.
- Ogg Vorbis: quality from -1 to 10. The default is 6.

### Track export options

- Include each track's own pause at its start, and the next track's pause at its end.
- File names use a template. The fields are `{track}`, `{track:02}`, `{disc}`, `{disc_track}`, `{project}`, `{title}`, `{performer}`, `{album}`, `{album_performer}`, `{isrc}`, `{upc}`, `{rate}` and `{bits}`. A preview shows the result. `{track}` counts from 1 on each CD. `{disc_track}` counts over the whole project, and `{project}` is the project's name.
- Put the files in a folder named after the album.

### Tags

Tags are written into the exported files. WAV has RIFF INFO and Broadcast WAV with ISRC. AIFF, MP3 and WAV can carry ID3. FLAC and Ogg Vorbis use Vorbis comments. The cover picture can be embedded if the album has one.

The inspector's File tags section holds extra tags that are written only into exported files, never onto the disc. Select a CD to set them for the whole album, or a track to set them for that track. A track's empty fields take the album's value, which shows in grey. The fields are subtitle, conductor, remixer, lyricist, publisher, copyright, mood, content group, tempo (BPM), key, language, original artist, original album, original lyricist, original year and lyrics. Use a three-letter code for the language, such as eng. ID3 and Vorbis comments carry all of them. RIFF INFO in WAV files carries only those it has a field for, such as the copyright, the language and the lyricist.

## App settings and project settings

Wyvern DDP keeps two kinds of settings apart.

- App settings belong to you and apply to every project. Open them from Wyvern DDP, Settings (Cmd comma), or the gear button.
- Project settings are saved inside the project file. Open them from File, Project Settings (Cmd Alt comma). Changes can be undone.

### App settings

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

### Project settings

| Tab | Contents |
| --- | --- |
| Disc | Sample rate, maximum disc length |
| Adding audio | Pause between tracks, markers before and after audio, disc end spacing, one lane per file |
| DDP and PQ sheet | Checksum file name, UPC/EAN on every PQ entry, dither for the 16-bit DDP render, PQ sheet notes, PQ sheet file name |
| Track table | Columns shown and their order |

Use app defaults replaces the project's settings with those from Settings, New projects. Make these the defaults copies the project's settings into them.

## Keyboard shortcuts

Single-key shortcuts do nothing while you are typing in a field or while a dialog is open. You can change them in Settings, Shortcuts. Shortcuts with Cmd are set in the menus.

Help, Keyboard Shortcuts (Cmd /, or ?) shows the current list. Help, Wyvern DDP Manual shows this manual in the app.

### Playback

| Key | Action |
| --- | --- |
| Space | Play or pause |
| Return | Play the selected track from its start |
| Left, Right | Previous or next marker |
| Home, End | Start or end of the disc |
| C | Cycle the range set on the ruler |
| Stop (no key by default) | Stop, and return to where playback started if that setting is on. Set a key in Settings, Shortcuts. |
| T | Preview the transition into the selected track |

### Editing

| Key | Action |
| --- | --- |
| M | Add a track marker at the playhead |
| I | Add an index at the playhead |
| S | Split clips at the playhead |
| Delete (or Backspace) | Delete the selected clips with their track markers, or the selected track marker |
| Shift Delete | Delete only the selected clips |
| Alt Delete | Delete the selected clips and close the gap |
| U | Mute or unmute the selected clips |
| E | End the track at the playhead |
| Comma, full stop | Nudge selected clips one frame earlier or later |
| Shift comma, Shift full stop | Nudge by one second |
| Escape | Clear the selection |
| Cmd A | Select every clip |
| Cmd C, Cmd V | Copy clips, paste at the playhead |
| Cmd Z, Cmd Shift Z | Undo, redo |
| Alt S | Split at the playhead (menu) |
| Ctrl Alt S | Split and start a track (menu) |

### Timeline

| Key | Action |
| --- | --- |
| = (or +) | Zoom in |
| - | Zoom out |
| Cmd = , Cmd - | Zoom in, zoom out (menu) |
| Cmd 0 | Zoom to fit |
| ] and [ | Taller and shorter waveforms |
| ? | Show keyboard shortcuts |
| Cmd scroll | Zoom around the pointer |
| Shift scroll | Scroll sideways |
| Alt scroll | Waveform height |
| Alt drag a track marker | Move it without its pause |
| Drag a clip's gain line | Change its gain (Shift: steps of 0.1 dB) |
| Double-click the marker strip | Add a track |

### Projects

| Key | Action |
| --- | --- |
| Cmd N | New project |
| Cmd O | Open project |
| Cmd W | Close project |
| Cmd S | Save |
| Cmd Shift S | Save as |
| Cmd Alt comma | Project settings |
| Cmd comma | Settings |
| Cmd I | Add audio files |
| Cmd Shift D | Write a DDP image |
| Cmd Shift E | Export tracks |
| Cmd Shift L | Switch between light and dark |
| Cmd / | Keyboard shortcuts |

The fade editor has its own keys, listed in [Editor keys](#editor-keys).

## Troubleshooting validation messages

Messages appear in the status bar list, beside the track they concern, and in the Write DDP Image dialog. Errors stop the write. Warnings and notes do not. In a multi-CD project each message starts with "CD n:".

| Message | Level | What to do |
| --- | --- | --- |
| The disc has no tracks | Error | Add audio or place a track marker. |
| n tracks, at most 99 are allowed | Error | Remove tracks or move some to a second CD. |
| Track 1 starts at ..., it must start at 00:02:00 or later | Error | Move track 1 later, or set its pause to at least 2 seconds. |
| Track n: pregap starts after index 01 | Error | Move the pause marker before the track start. |
| Track n starts before the previous track | Error | Move the track later, or shorten the previous track's indexes. |
| Track n: index nn is not after index nn | Error | Move the index so the indexes are in order. |
| Track n: more than 99 indexes | Error | Delete indexes. |
| Track n: an index lies beyond the end of the track | Error | Move the index inside the track, or delete it. |
| Track n is ... long, the minimum is 4 seconds | Error | Lengthen the track, or merge it with a neighbour. |
| Track n: ISRC must have 12 characters, got n | Error | Correct the ISRC. |
| Track n: ISRC must start with a two-letter country code | Error | Start the ISRC with letters. |
| Track n: ISRC registrant code (characters 3 to 5) must be letters or digits | Error | Correct the registrant code. |
| Track n: ISRC year and designation (characters 6 to 12) must be digits | Error | Use digits only in the last seven characters. |
| Tracks n and m share ISRC ... | Warning | Give each track its own ISRC, unless you intend the duplicate. |
| The disc is ..., longer than the subcode can express | Error | Shorten the disc below 99:59:74. |
| The disc is ..., longer than 79:57:74 needs overlength media | Warning | Shorten the disc, or confirm with the plant that overlength media is acceptable. |
| The disc is ..., longer than the configured maximum of ... | Warning | Shorten the disc, or raise the maximum in Project Settings, Disc. |
| UPC/EAN may only contain digits | Error | Remove letters and punctuation. Spaces and dashes are allowed. |
| UPC/EAN must have 12 (UPC-A) or 13 (EAN-13) digits, got n | Error | Enter the full code. |
| UPC/EAN check digit should be n | Error | Correct the code. The message gives the right check digit. |
| Album or track field: "x" cannot be written as ISO 8859-1 CD-Text | Error | Remove the character, or switch the CD's character set to MS-JIS. |
| Album or track field: "x" cannot be written as MS-JIS CD-Text | Error | Remove the character. Half-width katakana cannot be used. |
| CD-Text could not be built (message from the encoder) | Error | Shorten the text. The CD-Text block has a fixed size, and MS-JIS holds about half as much. |
| CD-Text track count differs from the disc | Error | Add or remove tracks to match, then retry. If it persists, edit any CD-Text field to rebuild it. |
| CD-Text has no album title | Warning | Enter an album title in the CD row of the table. |
| CD-Text has no title for track n | Warning | Enter the missing titles. |
| Track 1 has ... of hidden audio before its index 01 | Note | None. This is the intended hidden track. |
| There is audio from ... before track 1 starts, which players skip | Warning | Move track 1 to the start of the audio, or turn on Hidden audio before track 1. |
| "Hidden audio before track 1" is on, but there is no audio before index 01 | Warning | Turn the option off, or place audio before index 01. |
| Audio starts at ..., inside the first two seconds of the disc | Warning | Move the audio later so the first two seconds are silent. |
| Audio continues after the CD end marker and will be cut | Warning | Move the end marker after the last audio, or trim the clip. |
| Some clips or lanes are muted and will be silent | Warning | Unmute them, or delete them if you do not need them. |
| Audio file missing: path | Error | Restore the file, or right-click the clip and choose Replace audio file. |

Times in messages are CD times, minutes:seconds:frames.

### Verification messages

The report from File, Verify DDP Image uses the same timing and code rules, plus checks of the files themselves. Errors there mean the image on disk is wrong. Common ones:

| Message | What to do |
| --- | --- |
| MD5 name does not match | The file changed after the checksum was written. Write the image again. |
| name is missing | A file listed in the checksum file is not in the folder. Restore it. |
| DDPID: unknown version | The folder is not a DDP 2.00 image Wyvern DDP can read. |
| PQ descriptor has no lead-out (AA) entry | The PQ file is incomplete. Write the image again. |
| CD-Text pack CRC errors | `CDTEXT.BIN` is damaged. Write the image again. |

If a written image fails verification, write it again before sending it anywhere.
