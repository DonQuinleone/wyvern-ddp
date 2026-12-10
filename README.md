# Wyvern DDP

Wyvern DDP assembles audio into a Red Book CD master and writes DDP 2.00 images for replication: track and index markers, pregaps, ISRC, UPC/EAN, CD-Text and checksums.

![Wyvern DDP in dark mode](docs/screenshots/editor-dark.jpg)

![Wyvern DDP in light mode](docs/screenshots/editor-light.jpg)

## Layout

- `crates/wyvern-core`: the engine. Project model, audio import and conversion, mixing, Red Book validation, DDP 2.00 writer, reader and verifier, exports.
- `crates/wyvern-cli`: the `wyvern` command.
- `app`: the desktop editor (Tauri 2 and Svelte 5).
- `research`: the feature inventory of the application Wyvern replaces.

## Desktop app

Needs Rust, Node 20 or later and pnpm.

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
