# What is Wyvern DDP?

Wyvern DDP assembles audio into a Red Book CD master and writes DDP 2.00 images for replication. It handles track and index markers, pauses, ISRC, UPC/EAN, CD-Text and checksums, then checks every image it writes.

This guide assumes you know CD mastering: tracks, indexes, pregaps, PQ codes, CD-Text and ISRC. It explains how Wyvern DDP handles them.

Menu names are written as File, Save. Shortcuts are written for macOS. On Windows and Linux, read Cmd as Ctrl.

## What it does

- Lays out WAV, AIFF, FLAC, MP3 and Ogg files on a multi-lane timeline with track, index and pause markers, clip gain, fades and crossfades.
- Edits fades in a dedicated editor with preset and hand-drawn curves, crossfade overlap, and auditioning with pre-roll, post-roll, solo, bypass and loop.
- Runs projects at 44.1 to 384 kHz and renders the DDP at 44.1 kHz, 16-bit.
- Splits a project into several CDs, each written as its own DDP image with its own CD-Text and codes.
- Writes CD-Text in Latin-1 or Japanese (MS-JIS), and supports hidden audio before track 1.
- Writes and verifies DDP 2.00 images, PQ sheets and ZIP archives, and exports tracks, whole discs, cue sheets and track lists.

Ready to start? [Install Wyvern DDP](./installation), then follow [Getting started](./getting-started).
