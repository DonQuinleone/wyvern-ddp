# Analysis tools

## Find peaks

**Edit > Find Peaks** scans the whole disc and lists sample peak and true peak, with the loudest points by time. Click a line to move the playhead there. Peaks above -1 dBTP are highlighted. Press **Scan** again after changing gain.

<Shot name="peaks" alt="The Peaks dialog listing the loudest moments with sample and true peak" />

## Detect pauses

**Edit > Detect Pauses** cuts a continuous recording into tracks. Set a threshold (default -60 dBFS) and minimum duration (default 1.5 s), then press **Find pauses**. The list shows each stretch and marks those the options ignore. Check the result by ear. Settings are remembered.

<Shot name="pauses" alt="The Find pauses dialog with threshold, length and track options" />

| Option | Effect |
| --- | --- |
| Shortest track | Default 30 s. A pause that would leave a shorter track is ignored. |
| Always split after | Default 5 s. A longer pause always starts a track. |
| Make each pause the next track's pause | On by default: the pause becomes the track's pause (index 00) and the track starts where audio returns. Off: the track starts the "Track markers before the audio" distance before the audio. |
| Tracks | Add a track at each pause, or replace the track list. |
| Keep the tracks' CD-Text, ISRCs and flags | When replacing, track n keeps old track n's details. |

- Silence before the first audio never starts a track, nor (when adding) does a pause that already holds one.
- **Replace the track list** removes every track marker and index, then makes one track before the first pause and one after each pause. Disc details such as the UPC/EAN stay. A multi-CD project can only add tracks.

## Normalise

**Edit > Normalise Selected Clips** sets clip gain so each selected clip's loudest point reaches a target (every clip if none is selected). It changes gain, not audio, and can be undone. Silent clips cannot be normalised.

- Target: default -0.3 dBTP, any value up to 0.
- **Measure true peak** uses oversampling; off uses sample peak (dBFS).

| Mode | Result |
| --- | --- |
| Each clip on its own | Every clip reaches the target with its own gain. |
| Together, relative to the files' original levels | One gain for all, set by the loudest file; differences in clip gain are lost. Needs two or more clips. |
| Together, relative to the clips' current levels | Every clip's gain moves by the same amount so the loudest reaches the target; differences stay. Needs two or more clips. |
