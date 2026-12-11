# Editing clips and lanes

A lane is a track of the timeline. Clips on different lanes play at the same time and are summed. Clips on one lane that overlap crossfade.

## Moving and trimming

- Drag a clip to move it. With several clips selected they move together. Drag vertically to change lane.
- Drag an edge to trim. A trim never goes past the end of the source file.
- Press comma or full stop to nudge the selected clips one frame earlier or later. Hold Shift for one second (75 frames).
- With ripple on, moving or trimming a clip moves the later clips by the same amount.
- With snap on, edits snap to CD frames (Settings, General, "Snap edits to CD frames") and to clip edges, markers and the playhead.

## Splitting

- Edit, Split at Playhead (Alt S, or S) splits the clips under the playhead.
- Edit, Split and Start Track (Ctrl Alt S) splits at the playhead and adds a track there. This is the quick way to cut a continuous recording into tracks.
- Edit, Split at All Track Markers splits the clips at every track marker after the first.

## Deleting

| Action | Result |
| --- | --- |
| Delete | Removes the clips and their track markers |
| Shift Delete | Removes only the clips |
| Alt Delete | Removes the clips and closes the gap |

The context menu on a clip offers the same three choices.

## Gain and mute

- Set clip gain in the inspector, from -60 to +24 dB, or drag the gain line across the clip's waveform. Hold Shift while dragging for steps of 0.1 dB. The clip selection stays as it is.
- Press U to mute or unmute the selected clips. Muted clips and lanes are silent, and a warning reminds you.
- Reset gain on the clip menu returns the selected clips to unity gain. Remove fades takes off their fades. Each is unavailable when there is nothing to reset.
- Normalise sets gain from a measured peak. See [Analysis tools](./analysis).

## Other clip actions

- Copy (Cmd C) and paste (Cmd V) copy clips. They paste at the playhead.
- Move to the lane above or below sends clips to another lane.
- Replace audio file points a clip at a different file.
- Show in Finder opens the folder of the source file.
- Add lane, on the menu for empty space or on a lane's menu, adds a lane. Right-click a lane's M button, or the lane itself, for Mute lane and Remove lane. Remove lane asks first when the lane holds clips, because the clips are deleted with it. The last lane cannot be removed.
- A mono file plays on both sides by default. Change it to left only or right only in the inspector, or set the default in Settings, Adding audio.

## The end marker

The disc end marker sets the end of the last track. Audio after it is cut, and a warning says so. Drag it, press E on the last track, or use Move end of disc here on the timeline menu.
