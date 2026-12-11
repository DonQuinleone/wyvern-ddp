# Exports

| Export | Result |
| --- | --- |
| **File > Export Tracks** (Cmd Shift E) | One audio file per track, in WAV, AIFF, FLAC, MP3 or Ogg Vorbis |
| **File > Export Disc as One File** | The whole CD (or one CD) as a single file |
| **File > Export Cue Sheet and WAV** | A `.cue` file with its audio, lossless formats only |
| **File > Export PQ Sheet** | A PDF; see [PQ sheet](./ddp#pq-sheet) |
| **File > Export Track List as CSV** | One row per marker, with times, codes and every CD-Text field |

<Shot name="export" alt="The Export tracks dialog set to MP3 with file naming and tags" />

To export selected tracks only, right-click them in the track table and choose **Export this track**.

## Audio options

| Option | Choices |
| --- | --- |
| Format | WAV, AIFF, FLAC, MP3, Ogg Vorbis (lossless only for the cue sheet) |
| Sample rate | The project rate by default, or another. MP3 and Ogg Vorbis use 44.1 or 48 kHz. |
| Bit depth | 16, 24 or 32-bit float (not for FLAC) |
| Dither (TPDF) | When reducing word length. Off by default; unavailable at 32-bit float. |
| FLAC | Compression 0 (fastest) to 8 (smallest), default 5; all lossless |
| MP3 | Variable bitrate V0 (best) to V9, or constant 64 to 320 kbit/s |
| Ogg Vorbis | Quality -1 to 10, default 6 |

## Track options

- Include each track's own pause at its start and the next track's pause at its end.
- Put the files in a folder named after the album.
- File names use a template with a live preview: `{track}`, `{track:02}`, `{disc}`, `{disc_track}`, `{project}`, `{title}`, `{performer}`, `{album}`, `{album_performer}`, `{isrc}`, `{upc}`, `{rate}`, `{bits}`. `{track}` counts from 1 on each CD, `{disc_track}` over the whole project.

## Tags

Exports carry RIFF INFO and Broadcast WAV (with ISRC) in WAV, ID3 in AIFF, MP3 and WAV, and Vorbis comments in FLAC and Ogg Vorbis, with the cover picture embedded where the album has one.

The inspector's **File tags** section holds extra tags written only to exported files, never the disc. Select a CD to set them for the album or a track for that track; a track's empty fields take the album's value, shown in grey. Fields: subtitle, conductor, remixer, lyricist, publisher, copyright, mood, content group, tempo (BPM), key, language (three letters, such as eng), original artist, album, lyricist and year, and lyrics. ID3 and Vorbis comments carry all; RIFF INFO only those it has a field for (such as copyright, language, lyricist).
