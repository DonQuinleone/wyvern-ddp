# Exports

All exports are on the File menu.

| Export | Result |
| --- | --- |
| Export Tracks (Cmd Shift E) | One audio file per track, in WAV, AIFF, FLAC, MP3 or Ogg Vorbis |
| Export Disc as One File | The whole CD (or one CD) as a single file |
| Export Cue Sheet and WAV | A `.cue` file with its audio, in a lossless format only |
| Export PQ Sheet | The PQ sheet as a PDF |
| Export Track List as CSV | One row per marker, with times, codes and every CD-Text field |

Export one track from the track table by right-clicking its row and choosing Export this track, or several by selecting rows first.

## Audio options

- Format: WAV, AIFF or FLAC; also MP3 or Ogg Vorbis for tracks and the disc file. The cue sheet export is lossless only.
- Sample rate: the project rate by default, or another from the list. MP3 and Ogg Vorbis use 44.1 or 48 kHz.
- Bit depth: 16, 24 or 32-bit float. FLAC has no 32-bit option.
- FLAC: compression level from 0 (fastest) to 8 (smallest). The default is 5. Every level is lossless.
- Dither when reducing word length (TPDF). It is off and unavailable at 32-bit float.
- MP3: variable bitrate with a quality from V0 (best) to V9, or constant bitrate from 64 to 320 kbit/s.
- Ogg Vorbis: quality from -1 to 10. The default is 6.

## Track export options

- Include each track's own pause at its start, and the next track's pause at its end.
- File names use a template. The fields are `{track}`, `{track:02}`, `{disc}`, `{disc_track}`, `{project}`, `{title}`, `{performer}`, `{album}`, `{album_performer}`, `{isrc}`, `{upc}`, `{rate}` and `{bits}`. A preview shows the result. `{track}` counts from 1 on each CD. `{disc_track}` counts over the whole project, and `{project}` is the project's name.
- Put the files in a folder named after the album.

## Tags

Tags are written into the exported files. WAV has RIFF INFO and Broadcast WAV with ISRC. AIFF, MP3 and WAV can carry ID3. FLAC and Ogg Vorbis use Vorbis comments. The cover picture can be embedded if the album has one.

The inspector's File tags section holds extra tags that are written only into exported files, never onto the disc. Select a CD to set them for the whole album, or a track to set them for that track. A track's empty fields take the album's value, which shows in grey. The fields are subtitle, conductor, remixer, lyricist, publisher, copyright, mood, content group, tempo (BPM), key, language, original artist, original album, original lyricist, original year and lyrics. Use a three-letter code for the language, such as eng. ID3 and Vorbis comments carry all of them. RIFF INFO in WAV files carries only those it has a field for, such as the copyright, the language and the lyricist.
