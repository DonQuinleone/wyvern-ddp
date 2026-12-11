<div align="center">

<img src="docs/public/icon.png" width="112" height="112" alt="">

# Wyvern DDP

**Assemble audio into a Red Book CD master and write DDP 2.00 images for replication.**

[![Release](https://img.shields.io/github/v/release/DonQuinleone/wyvern-ddp?include_prereleases&label=release)](https://github.com/DonQuinleone/wyvern-ddp/releases)
[![CI](https://github.com/DonQuinleone/wyvern-ddp/actions/workflows/ci.yml/badge.svg)](https://github.com/DonQuinleone/wyvern-ddp/actions/workflows/ci.yml)
[![Licence: MIT](https://img.shields.io/github/license/DonQuinleone/wyvern-ddp)](LICENSE)
![Platforms](https://img.shields.io/badge/platforms-macOS%20%7C%20Windows%20%7C%20Linux-8f9cff)

[Documentation](https://donquinleone.github.io/wyvern-ddp/) · [Download](https://github.com/DonQuinleone/wyvern-ddp/releases) · [Report a bug](https://github.com/DonQuinleone/wyvern-ddp/issues/new/choose)

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/public/screenshots/editor-light.webp">
  <img src="docs/public/screenshots/editor-dark.webp" alt="The Wyvern DDP editor with a five-track album: timeline, track table, meters and inspector">
</picture>

</div>

## Features

- **DDP 2.00 you can trust.** Writes DDPID, DDPMS, PQ descriptor, image and CD-Text with MD5 checksums, then reads the image back and verifies it.
- **Every Red Book detail.** Track and index markers, pauses, hidden tracks, ISRC, UPC/EAN and copy and pre-emphasis flags, validated as you edit.
- **CD-Text in two scripts.** Album and track CD-Text in Latin-1 or Japanese (MS-JIS).
- **A real fade editor.** Preset and hand-drawn curves, crossfades, and auditioning with pre-roll, post-roll, solo, bypass and loop.
- **High-resolution projects.** Work at 44.1 to 384 kHz; the master renders to 44.1 kHz, 16-bit, with dither you control.
- **Multi-CD projects.** Split a project into several discs, each with its own DDP image, CD-Text and codes.
- **Exports for everyone downstream.** PQ sheets, cue sheets, CSV track lists, and tagged WAV, AIFF, FLAC, MP3 and Ogg Vorbis files.
- **Loudness and level meters.** Peak, true peak, EBU R128 loudness, goniometer and correlation.
- **Dark first, light too.** A native-feeling editor for macOS, Windows and Linux.

## Installation

Download the build for your system from the [releases page](https://github.com/DonQuinleone/wyvern-ddp/releases):

| System | Package |
| --- | --- |
| macOS 12 or later | Universal `.dmg` (Apple silicon and Intel) |
| Windows 10 or 11 (x64) | `-setup.exe` or `.msi` |
| Linux (x86_64) | `.AppImage`, `.deb` or `.rpm` |

Builds are not code-signed yet; the [installation guide](https://donquinleone.github.io/wyvern-ddp/guide/installation) explains how to open them.

## Quick start

1. Choose File, New Project, then File, Add Audio Files. Each file becomes a track.
2. Fill in CD-Text, ISRCs and the UPC/EAN in the track table and inspector.
3. Choose File, Write DDP Image. Wyvern DDP writes the image, then verifies it.

The [user guide](https://donquinleone.github.io/wyvern-ddp/guide/getting-started) covers everything else. It also ships inside the app under Help, Wyvern DDP Manual.

## Command-line tool

`wyvern` builds and checks DDP images from scripts:

```bash
cargo install --path crates/wyvern-cli
```

```bash
wyvern build album.wyvern album-ddp && wyvern verify album-ddp
```

See the [command-line reference](https://donquinleone.github.io/wyvern-ddp/guide/cli).

## Contributing

Bug reports, ideas and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) explains how to build Wyvern DDP from source, run the tests and propose a change. Report security issues privately as described in [SECURITY.md](SECURITY.md).

## Licence

Wyvern DDP is released under the [MIT licence](LICENSE). MP3 export uses [LAME](https://lame.sourceforge.io), under the GNU LGPL; see [THIRD-PARTY-NOTICES.md](licenses/THIRD-PARTY-NOTICES.md) and the full [third-party licences](licenses/THIRD-PARTY-LICENSES.md).

Built with [Tauri](https://tauri.app), [Svelte](https://svelte.dev) and [Symphonia](https://github.com/pdeljanov/Symphonia).
