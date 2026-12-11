# Sample rates

A project runs at 44.1, 48, 88.2, 96, 176.4, 192, 352.8 or 384 kHz. Set it in File, Project Settings, Disc. Positions on the timeline and in the DDP stay on the 1/44100 s grid at every rate.

- Playback and audio exports run at the project rate.
- The DDP image is always 44.1 kHz and 16-bit. A project at a higher rate is resampled, with TPDF dither when the word length is reduced. Audio that is already exact 16-bit at 44.1 kHz is copied bit for bit. Turn off File, Project Settings, DDP and PQ sheet, "Dither the 16-bit render of the DDP" to round to 16 bits without dither.
- Playback uses the output device's rate. Settings, Playback, Sample rate chooses the project rate when the device can play it, or the device's own rate. Wyvern DDP resamples playback when the device runs at another rate.
- Changing the project rate converts the audio already in the project. Wyvern DDP asks before converting.
- When you add a file at another rate, you can use that rate as the project rate (if it is one of the eight), or convert the file to the project rate. Tick Apply to all files in this import to answer once.
- Files are converted when they enter the project. The inspector shows "Converted to ... float" for a converted source.
- MP3 and Ogg Vorbis exports use 44.1 or 48 kHz, whichever is nearer.
