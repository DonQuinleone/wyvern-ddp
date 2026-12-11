# Editing clips and lanes

A lane is a track of the timeline. Clips on different lanes play together and are summed; clips that overlap on one lane crossfade (see [Fades](./fades)).

## Move, trim and split

- Drag a clip to move it (selected clips move together); drag vertically to change lane. Drag an edge to trim, never past the end of the source file.
- Comma and full stop nudge selected clips one frame; add Shift for one second.
- With **Ripple** on, moving or trimming a clip moves later clips too. With **Snap** on, edits snap to clip edges, markers and the playhead, and to CD frames if **Wyvern DDP > Settings > General > Snap edits to CD frames** is on.
- Copy and paste (Cmd C, Cmd V) paste at the playhead.
- **Edit > Split at Playhead** (Alt S, or S) splits the clips under the playhead. **Edit > Split and Start Track** (Ctrl Alt S) also adds a track there: the quick way to cut a continuous recording into tracks. **Edit > Split at All Track Markers** splits at every marker after the first.

## Delete

| Key | Result |
| --- | --- |
| Delete | Removes the clips and their track markers |
| Shift Delete | Removes only the clips |
| Alt Delete | Removes the clips and closes the gap |

The clip context menu has the same three.

## Gain and mute

- Set gain (-60 to +24 dB) in the inspector, or drag the gain line across the waveform (Shift: 0.1 dB steps). **Reset gain** and **Remove fades** are on the clip menu. To set gain from a measured peak, see [Normalise](./analysis#normalise).
- Press U to mute or unmute selected clips. Muted clips and lanes are silent, with a warning.
- A mono file plays on both sides by default. Choose left only or right only in the inspector, or set the default in **Wyvern DDP > Settings > Adding audio**.

<Shot name="clip-inspector" only="dark" alt="The clip inspector with gain, mute, fades and file details" />

## Lanes and files

- **Add lane** is on the empty-space and lane menus. Right-click a lane or its **M** button for **Mute lane** and **Remove lane**, which asks first if the lane holds clips, because they go with it. The last lane stays.
- The clip menu also has **Move to the lane above or below**, **Replace audio file** and **Show in Finder**.
- The disc end marker ends the last track; audio after it is cut, with a warning. Drag it, press E on the last track, or use **Move end of disc here**.
