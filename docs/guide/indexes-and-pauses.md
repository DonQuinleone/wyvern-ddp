# Indexes and pauses

## Pauses

A pause is the silence or audio before a track's start, shown on players as index 00 (validation messages and PQ data call it a pregap).

<Shot name="inspector" alt="The track inspector with CD-Text fields and the pause before the track" />

- **Set:** drag the dashed marker before the track's flag, type a time in the **Pause** column, or use the inspector (**None** removes it, **2 s** sets two seconds). The marker's context menu has **Add 2-second pause** and **Remove pause**.
- Track 1's pause is the gap from 00:00:00 to its start, at least 2 seconds.
- A pause may contain audio, so a track can begin before its index 01, as in a continuous mix.

## Indexes

Indexes divide a track into parts reachable with index search. They are numbered from 02; index 01 is the track start.

- **Add:** press I at the playhead, or use **Add index here** on the timeline menu or **Add index at playhead** in the table.
- **Move:** edit the time in the table or drag the marker. Indexes must be in order and inside the track.
- **Delete:** use the **x** button in the table or the marker's context menu.

## Hidden track before track 1

Audio in track 1's pause, before its index 01, is a hidden track. Players start at index 01, so listeners reach it only by rewinding from track 1.

1. Move track 1's start to where the main programme begins, leaving the disc's first 2 seconds silent.
2. Select track 1 and turn on **Hidden audio before track 1** in the inspector.

| State | Check result |
| --- | --- |
| On, with audio before index 01 | Note |
| Off, with audio before index 01 | Warning |
| On, with no audio before index 01 | Warning |
| Audio in the first two seconds of the disc | Warning: most players and drives cannot read it |
