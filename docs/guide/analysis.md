# Analysis tools

All are on the Edit menu.

## Find peaks

Edit, Find Peaks scans the whole disc and lists the sample peak and true peak, with the loudest points listed by time. Click a line to move the playhead there. Peaks above -1 dBTP are highlighted. Press Scan again after changing gain.

## Detect pauses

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

## Normalise

Edit, Normalise Selected Clips sets clip gain so the loudest point of each selected clip reaches a target. With no clips selected, it applies to every clip.

- Target defaults to -0.3 dBTP. It can be any value up to 0.
- Measure true peak measures with oversampling. Turn it off to use sample peak (dBFS).
- Each clip on its own gives every clip its own gain, so each reaches the target.
- Together, relative to the files' original levels gives every clip the same gain, set by the loudest file. Differences in the clips' own gain are lost. It needs at least two clips.
- Together, relative to the clips' current levels moves every clip's gain by the same amount, so the loudest clip at its current gain reaches the target and the differences between clips stay. It needs at least two clips.
- It changes gain, not audio. You can see the result in the inspector and undo it.
- Silent clips cannot be normalised.
