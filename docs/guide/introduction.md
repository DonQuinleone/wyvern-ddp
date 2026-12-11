# What is Wyvern DDP?

Wyvern DDP assembles audio into a Red Book CD master and writes DDP 2.00 images for replication. It handles track and index markers, pauses, ISRC, UPC/EAN, CD-Text and checksums, and checks every image it writes.

<Shot name="editor" wide alt="The Wyvern DDP window with a five-track album: timeline, track table, meters and inspector" />

This guide assumes you know CD mastering: tracks, indexes, pregaps, PQ codes, CD-Text and ISRC. Menus are shown as **Menu > Item**. Shortcuts are for macOS; on Windows and Linux, read Cmd as Ctrl.

- Lay out WAV, AIFF, FLAC, MP3 and Ogg files on a multi-lane timeline with markers, clip gain, fades and crossfades.
- Work at 44.1 to 384 kHz; the DDP is rendered at 44.1 kHz, 16-bit.
- Split a project into several CDs, each written as its own DDP image.
- Write CD-Text in Latin-1 or Japanese (MS-JIS), with optional hidden audio before track 1.
- Write and verify DDP images, PQ sheets and ZIP archives, and export tracks, discs, cue sheets and track lists.

[Install Wyvern DDP](./installation), then follow [Getting started](./getting-started).
