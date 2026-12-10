First pre-release of Wyvern DDP: a CD mastering editor that writes and verifies DDP 2.00 images.

- Editor: tracks, indexes, pauses, CD-Text (Latin-1 and MS-JIS), ISRC and UPC/EAN, multi-lane clips with gain and fades, a fade editor with auditioning, loudness and true-peak meters.
- DDP: writes DDP 2.00 with MD5 checksums, PQ sheet and optional zip, then checks the image it wrote. Opens existing DDP images after checking them.
- Exports: WAV, AIFF, FLAC, MP3 and Ogg Vorbis per track or as one file, cue sheets and CSV.
- Projects at 44.1 to 384 kHz, multi-CD projects and hidden tracks before track 1.
- CD burning is not in this release.

## Installing

The builds are not code-signed yet.

- **macOS** (universal: Apple silicon and Intel): open the `.dmg` and drag Wyvern DDP to Applications. On first launch macOS refuses to open it; go to System Settings, Privacy & Security, and choose Open Anyway.
- **Windows** (x64): run the `-setup.exe` or the `.msi`. If SmartScreen warns, choose More info, then Run anyway.
- **Linux** (x86_64): use the `.AppImage`, `.deb` or `.rpm`.

## Licence

Wyvern DDP is MIT-licensed. It includes LAME (GNU LGPL) for MP3 encoding; the source code archives attached to this release are the complete source of these builds, so you can rebuild them against a modified LAME. Third-party licences are bundled with the app.
