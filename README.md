# Wyvern DDP

Wyvern DDP assembles audio into a Red Book CD master and writes DDP 2.00 images for replication: track and index markers, pregaps, ISRC, UPC/EAN, CD-Text and checksums.

![Wyvern DDP in dark mode](docs/screenshots/editor-dark.jpg)

![Wyvern DDP in light mode](docs/screenshots/editor-light.jpg)

## What it does

- Lays out WAV, AIFF, FLAC, MP3 and Ogg files on a multi-lane timeline with track, index and pause markers, clip gain, fades and crossfades.
- Edits fades in a dedicated editor: preset and hand-drawn curves, crossfade overlap and centre, and auditioning with pre-roll, post-roll, solo, bypass and loop.
- Runs projects at 44.1 to 384 kHz and renders the DDP at 44.1 kHz, 16-bit.
- Splits a project into several CDs, each written as its own DDP image with its own CD-Text and codes.
- Writes CD-Text in Latin-1 or Japanese (MS-JIS), and supports hidden audio before track 1.
- Writes and verifies DDP 2.00 images, PQ sheets and ZIPs, and exports tracks, whole discs, cue sheets and track lists (WAV, AIFF, FLAC, MP3, Ogg Vorbis, CSV).
- Keeps app settings (Wyvern DDP, Settings) apart from project settings (File, Project Settings), which are saved in the project.

![The fade editor in dark mode](docs/screenshots/fade-editor-dark.jpg)

![The fade editor in light mode](docs/screenshots/fade-editor-light.jpg)

## Layout

- `crates/wyvern-core`: the engine. Project model, audio import and conversion, mixing, Red Book validation, DDP 2.00 writer, reader and verifier, exports.
- `crates/wyvern-cli`: the `wyvern` command.
- `app`: the desktop editor (Tauri 2 and Svelte 5).
- `research`: the feature inventory of the application Wyvern replaces.

## Desktop app

Needs Rust, Node 26 or later and pnpm.

```bash
pnpm --dir app install
```

```bash
pnpm --dir app tauri dev
```

`pnpm --dir app tauri build` makes the `.app` and `.dmg` under `target/release/bundle`.

## Command line

```bash
cargo run -p wyvern-cli -- new album.wyvern one.wav two.flac --title "Album" --performer "Artist" --upc 4006381333931
```

```bash
cargo run -p wyvern-cli -- build album.wyvern album-ddp
```

```bash
cargo run -p wyvern-cli -- verify album-ddp
```

`wyvern info <dir>` prints the PQ listing and CD-Text; add `--json` for machine-readable output.

## Tests

```bash
cargo test
```

The DDP tests compare Wyvern's PQ descriptor, map stream and CD-Text byte for byte against filesets written by two independent tools (`crates/wyvern-core/tests/fixtures`), and the end-to-end tests check that untouched 16-bit audio reaches IMAGE.DAT bit for bit.

## Licence

Wyvern DDP is released under the [MIT licence](LICENSE). MP3 export links LAME, which is under the GNU LGPL; see [licenses/THIRD-PARTY-NOTICES.md](licenses/THIRD-PARTY-NOTICES.md). Because LAME is linked statically, every binary release must ship with Wyvern's complete source.
