# Fades and the fade editor

Every clip has a fade in and a fade out, each with a length and a curve. Drag the handles at a clip's top corners, set a length (ms) and curve in the inspector, or use the fade editor.

<Shot name="fades" wide alt="The fade editor showing an equal-power fade out over the waveform" />

## Open the fade editor

Double-click a fade handle, clip edge or fade region, right-click a clip and choose **Edit fades**, or use **Edit fade in** or **Edit fade out** in the inspector. When a clip overlaps or touches the previous clip on its lane, its fade in and the other's fade out form a crossfade and the editor shows both sides.

## Curves

Presets: Linear, Equal power, S-curve, Cosine, Exponential, Exponential steep, Logarithmic and Logarithmic steep.

To draw a curve, press **Draw** (D) or the pen on **Custom**. Click to add a point, drag to move it, double-click or Alt-click to remove it. The ends stay at silence and full level. Choosing a preset afterwards keeps your points; **Custom** brings them back.

## Length and crossfades

- Drag the tab on the ruler to set a fade's length, or type it in milliseconds or CD frames.
- **Link** (the chain button) mirrors one side onto the other.
- **Overlap** sets how far the clips overlap, using audio beyond each clip's edge. The music stays put on the disc.
- Drag the ruler's diamond, or use the **Centre** arrows or Left and Right (Shift: ten frames), to move the crossfade centre, trading audio between the clips without moving the music.
- The dashed line is the sum of both sides: power sum is flat for uncorrelated material, amplitude sum for identical, in-phase material.

## Audition and close

Set pre-roll and post-roll (2 s by default) in the editor. Edits are heard on the next loop pass. The audition runs on a temporary copy, so your project and undo history are untouched. **Done** keeps your changes as normal undo steps; **Cancel** restores the project as it was on opening.

## Editor keys

| Key | Action |
| --- | --- |
| Space | Play or stop, through the fade with pre-roll and post-roll |
| O, I | Hear the outgoing or incoming side only |
| B | Bypass fades (a straight cut at the centre for a crossfade) |
| L | Loop |
| D | Draw mode |
| 1, 2 | Select the outgoing or incoming side |
| = and - | Zoom in and out |
| 0 | Fit the fade |
| Left, Right | Move the crossfade one frame (Shift: ten) |
| Return, Escape | Done, Cancel |
