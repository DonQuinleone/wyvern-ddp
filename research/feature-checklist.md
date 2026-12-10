# Wyvern DDP feature checklist

Tick what Wyvern must cover. IDs match [hofa-inventory.md](hofa-inventory.md). The tag after each item is my proposed milestone: **M1** DDP engine, **M2** editor UI, **M3** export and validation, **M4** burning, **later** after v1, **skip** not planned. Change any tag you disagree with.

## Project and files

- [ ] Projects in tabs, restore tabs on start (WIN-09, PRF-01) · M2
- [ ] New, open, save, save as, close, recent projects (MNU-02 to MNU-06) · M2
- [ ] Project backup to folder with all audio (MNU-07, EXP-12) · M3
- [ ] Undo and redo of every edit (WIN-01, MNU-25) · M2
- [ ] Unsaved-changes marker in the title (WIN-05) · M2
- [ ] Multi-CD projects: start new CD here, glue with next or previous (CTX-02) · later

## Track table and metadata

- [ ] Table of tracks, pregaps, indexes and end with CD time and duration (WIN-10) · M2
- [ ] Inline editing with album values propagating to tracks (WIN-11) · M2
- [ ] Fill down per column, ISRC auto-increment (WIN-12) · M2
- [ ] Copy a column (WIN-13) · M2
- [ ] Delete marker and save single track from a row (WIN-14, EXP-05) · M2
- [ ] Move pregap or index marker to a clip boundary (WIN-15) · M2
- [ ] Shift CD-Text and ISRC to the next or previous track (WIN-16) · M2
- [ ] Show, hide and reorder columns per project (WIN-10, PRF-04) · M2
- [ ] CD-Text fields: title, performer, songwriter, composer, arranger, message, genre, album and track (PRF-04) · M1
- [ ] UPC/EAN and ISRC with live validation (VAL-01, VAL-02) · M1
- [ ] Extended file tags (genre, year, publisher, copyright, lyrics and so on) for audio exports only (PRF-04) · M3
- [ ] Cover picture (WIN-18, IMP-12) · M3
- [ ] CD-Text in Shift-JIS (PRF-03) · later

## Markers and timeline

- [ ] Add track start, set track end, add subindex at the playhead (WIN-17, KEY-03 to KEY-05) · M2
- [ ] Track start, pregap, index and CD-end markers on the timeline (WIN-24) · M2
- [ ] Default pause between clips (WIN-04, PRF-01) · M2
- [ ] Default marker distances before and after tracks (PRF-01) · M2
- [ ] Pause detection to build the track list (MNU-32, DLG-09) · M3
- [ ] Hidden track in track 1's pregap (VAL-06, PRF-03) · later

## Audio editing

- [ ] Clips on multiple lanes with mute (WIN-24, KEY-06) · M2
- [ ] Slide and insert edit modes, snap (WIN-02, WIN-03) · M2
- [ ] Clip gain, reset level (WIN-24, CTX-01) · M2
- [ ] Fade in and out with curve types, cross-fades on overlap (WIN-24, CTX-04) · M2
- [ ] Select all, copy, paste clips (MNU-26) · M2
- [ ] Slice at playhead, slice and add track start, slice all at markers (MNU-27 to MNU-29) · M2
- [ ] Delete clips: with markers, clips only, close gaps (CTX-01, KEY-08) · M2
- [ ] Move clip to the lane above or below; nudge with arrow keys (CTX-01, KEY-09) · M2
- [ ] Show audio file in Finder, replace audio file (CTX-01) · M2
- [ ] Normalise selected clips, peak or true peak (MNU-30, DLG-13) · M3
- [ ] Find peaks in the mix (MNU-31, DLG-14) · M3
- [ ] Wave zoom horizontal and vertical (WIN-25, KEY-01) · M2
- [ ] Clip, track and master plugin chains, AU and VST3 (WIN-26, PRF-06) · later
- [ ] Render cache (MNU-22, EXP-10, PRF-01) · later, only if plugins arrive

## Playback and metering

- [ ] Transport: play, stop, previous and next marker, cycle (WIN-19, KEY-07) · M2
- [ ] Track-transition playback with set times (WIN-19, PRF-09) · M2
- [ ] Auto cycle range around the playhead (PRF-09) · M2
- [ ] Track time and CD time, elapsed or remaining (WIN-20, PRF-02) · M2
- [ ] Peak meters with hold and true peak (WIN-21, PRF-02) · M2
- [ ] EBU R128 loudness: momentary or short-term, integrated, LRA (WIN-21, PRF-02) · M2
- [ ] Goniometer and correlation meter (WIN-21, PRF-02) · M2
- [ ] Monitor volume (WIN-23) · M2
- [ ] Audio device, rate, bit depth, buffer size (PRF-09) · M2

## Import

- [ ] WAV/BWF, AIFF, FLAC (IMP-01 to IMP-03) · M1
- [ ] MP3 and Ogg Vorbis (IMP-04) · M3
- [ ] Sample-rate conversion on import or a project rate up to 384 kHz (DLG-02, WIN-07) · M1
- [ ] Mono to both channels, left or right; stereo file pairs (IMP-05, PRF-05) · M2
- [ ] Track titles from file names with clean-up options (IMP-07, PRF-05) · M2
- [ ] CD tracks from cue markers inside audio files (IMP-06, PRF-05) · M3
- [ ] New lane per file, sorting dialog on multi-file import (PRF-05) · M2
- [ ] Drag and drop audio into the timeline (WIN-28) · M2
- [ ] DDP image import with MD5 verification (IMP-08, DLG-10) · M1
- [ ] Cue sheet import (IMP-09) · M3
- [ ] Audio CD rip (IMP-10, DLG-15) · later

## Export

- [ ] DDP 2.00 image: DDPID, DDPMS, PQDESCR, IMAGE.DAT, CDTEXT.BIN (EXP-01) · M1
- [ ] MD5 checksum file with configurable name (EXP-01, PRF-07) · M1
- [ ] Optional zip of the DDP (DLG-04) · M3
- [ ] PQ sheet PDF with logo and custom text (EXP-06, PRF-07) · M3
- [ ] Track audio export: WAV/BWF, AIFF, FLAC (EXP-02) · M3
- [ ] Track audio export: MP3 and Ogg Vorbis (EXP-02) · later
- [ ] Rate and bit-depth conversion with dither settings (PRF-03, PRF-08) · M3
- [ ] Pregap inclusion options (PRF-08) · M3
- [ ] Tags: RIFF INFO, BWF aXML ISRC, ID3, Vorbis comments, cover art (PRF-04, PRF-08) · M3
- [ ] Filename template with live preview, subfolder per project (PRF-08) · M3
- [ ] Whole CD as one audio file (EXP-03) · M3
- [ ] CSV of the table (EXP-08) · M3
- [ ] Cue sheet export (EXP-13, not in HOFA) · M3
- [ ] itmsp package for iTunes Producer (EXP-09, DLG-07) · later
- [ ] Vinyl mode: sides, side exports, vinyl PDF (WIN-06, EXP-04, EXP-07) · later
- [ ] Enhanced CD data session (ISO) (MNU-23, MNU-24, EXP-11) · later

## Validation

- [ ] Red Book limits: tracks, indexes, track length, first pregap, CD length (VAL-03, PRF-03) · M1
- [ ] Marker placement rules (VAL-04) · M1
- [ ] CD-Text character set and completeness (VAL-05) · M1
- [ ] Verify an existing DDP folder without importing it (not in HOFA) · M3

## Burning

- [ ] Burn audio CD with CD-Text, ISRC, UPC/EAN: drive, speed, copies, eject (BRN-01, DLG-05) · M4
- [ ] Pre-burn checks and warnings (BRN-02) · M4
- [ ] Simulate and verify after burn (BRN-03, not in HOFA) · M4

## Settings and app

- [ ] Settings for everything above, with reset to defaults (PRF-01 to PRF-09) · M2
- [ ] Configurable keyboard shortcuts (KEY-01 to KEY-10) · M2
- [ ] Time display format (PRF-02) · M2
- [ ] Light and dark themes, dark first · M2
- [ ] Hover help on by default · M2
- [ ] Translations (PRF-02) · later
- [ ] Update check (MNU-36) · later
