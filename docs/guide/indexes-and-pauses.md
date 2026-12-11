# Indexes and pauses

## Pauses

A pause is the silence or audio before a track's start, shown on players as index 00. Wyvern DDP calls it a pause in the interface and a pregap in validation messages and the PQ data.

- The pause runs from the dashed marker to the track's flag. Drag the dashed marker, type a time in the Pause column, or use the inspector.
- In the inspector, None removes the pause and 2 s sets a two-second pause.
- Track 1's pause is the gap from 00:00:00 to its start. It must be at least 2 seconds.
- A pause may contain audio. That is how a track begins before its index 01, as in a continuous mix.
- The right-click menu on a track marker has Add 2-second pause and Remove pause.

## Indexes

Indexes divide a track into parts that players with index search can reach.

- Press I to add an index at the playhead, or use Add index here on the timeline menu or Add index at playhead in the table.
- Indexes are numbered from 02. Index 01 is the track start.
- Edit an index time in the table, or drag its marker on the timeline.
- Indexes must be in order and must lie inside the track.
- Delete an index with the x button in the table or the context menu on the marker.

## Hidden track before track 1

Audio placed in track 1's pause, before its index 01, is a hidden track. Players start at index 01, so a listener only hears it by rewinding from the start of track 1.

To make one, move track 1's start to where the main programme begins and leave the first 2 seconds of the disc silent. Then select track 1 and turn on Hidden audio before track 1 in the inspector.

- With it on, the check reports the hidden audio as a note.
- With it off, audio before track 1 raises a warning, so you do not leave it there by accident.
- With it on but no audio before index 01, you get a warning.
- Audio inside the first two seconds of the disc raises a separate warning, because most players and drives cannot read it.
