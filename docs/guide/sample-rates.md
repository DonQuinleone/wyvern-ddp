# Sample rates

A project runs at 44.1, 48, 88.2, 96, 176.4, 192, 352.8 or 384 kHz, set in **File > Project Settings > Disc**. Positions stay on the 1/44100 s grid at every rate.

| Topic | Behaviour |
| --- | --- |
| DDP image | Always 44.1 kHz, 16-bit. Higher rates are resampled, with TPDF dither when the word length drops; audio already exact 16-bit at 44.1 kHz is copied bit for bit. Turn off **File > Project Settings > DDP and PQ sheet > Dither the 16-bit render of the DDP** to round without dither. |
| Audio exports | Use the project rate. MP3 and Ogg Vorbis use 44.1 or 48 kHz, whichever is nearer. |
| Playback | Uses the output device's rate. **Wyvern DDP > Settings > Playback > Sample rate** picks the project rate if the device can play it, or the device's own; playback is resampled if they differ. |
| Changing the project rate | Converts the project's audio, after asking. |
| Adding a file at another rate | Adopt its rate (if it is one of the eight) or convert the file. Tick **Apply to all files in this import** to answer once. The inspector shows "Converted to ... float". |
