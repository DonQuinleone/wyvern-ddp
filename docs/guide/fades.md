# Fades and the fade editor

Every clip has a fade in and a fade out, each with a length and a curve. Set them three ways:

- Drag the fade handles at the top corners of a clip on the timeline.
- Type a length in milliseconds and choose a curve in the inspector.
- Open the fade editor.

## Opening the fade editor

Double-click a fade handle, a clip edge or a fade region. Or right-click a clip and choose Edit fades, or use Edit fade in or Edit fade out in the inspector. The editor opens on the side you chose.

When one clip overlaps or touches the previous clip on the same lane, its fade in and the other clip's fade out form a crossfade. The editor then shows both sides. For a lone fade it shows one.

## Curves

The presets are Linear, Equal power, S-curve, Cosine, Exponential, Exponential steep, Logarithmic and Logarithmic steep. Each preset button shows its shape. Pick one for a side to apply it.

## Drawing a curve

1. Press Draw, or the pen button on the Custom preset, or press D.
2. Click on the curve area to add a point. Drag a point to move it. Double-click a point, or Alt-click it, to remove it.
3. The curve passes smoothly through the points. The ends are fixed at silence and full level.

Choosing a preset after drawing keeps the points in the project. Choosing Custom again brings them back. Drawing from a preset starts from that preset's shape.

## Length and crossfades

- Drag the tab on the ruler to set a fade's length. Or type it in milliseconds or in CD frames.
- Link (the chain button) mirrors one side onto the other, for a symmetric crossfade.
- Overlap sets how far the two clips overlap, using the audio beyond each clip's edge. The music stays where it is on the disc.
- Drag the diamond on the ruler to move the centre of the crossfade. Or use the Centre arrows or the Left and Right keys. Shift moves ten frames at a time. This trades audio between the clips without moving the music.
- The dashed line shows the sum of both sides. Power sum is flat for uncorrelated material. Amplitude sum is flat for identical, in-phase material.
- The readout shows the gain of each side and the sum under the pointer.

## Auditioning

- Play (Space) plays through the fade with pre-roll before it and post-roll after it. Set both in seconds in the editor. They default to 2 s.
- Outgoing only (O) and Incoming only (I) solo one side of a crossfade.
- Bypass fades (B) compares with no fade, or with a straight cut at the centre for a crossfade.
- Loop (L) repeats the audition. Edits are heard on the next pass.
- The audition uses a temporary copy of the project. Your project and its undo history are not touched.

## Closing

Done (Return) keeps your changes. Cancel (Escape) restores the project to how it was when you opened the editor. Changes made in the editor are undoable as normal steps afterwards.

## Editor keys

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
