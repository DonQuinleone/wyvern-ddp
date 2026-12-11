# Command-line tool

The `wyvern` command builds and checks DDP images without the editor, for scripts and batch work. Build it from source:

```bash
cargo install --path crates/wyvern-cli
```

## Commands

| Command | What it does |
| --- | --- |
| `wyvern new <project> <audio>... [--title] [--performer] [--upc]` | Creates a project from audio files, one track per file. `--upc` takes a UPC-A or EAN-13 barcode. |
| `wyvern validate <project>` | Checks a project against the Red Book rules. |
| `wyvern build <project> <out> [--overwrite]` | Renders a project to a DDP 2.00 fileset. A multi-CD project gets one fileset per CD, in folders named after `out` with " CD1", " CD2" and so on appended. |
| `wyvern verify <ddp>` | Verifies a DDP fileset: structure, PQ, CD-Text and checksums. |
| `wyvern info <ddp> [--json]` | Prints the PQ listing and CD-Text of a DDP fileset, or JSON for other tools. |

## Example

```bash
wyvern new album.wyvern one.wav two.flac --title "Harbour Lights" --performer "The Example Ensemble" --upc 4006381333931
```

```bash
wyvern build album.wyvern album-ddp
```

```bash
wyvern verify album-ddp
```

Projects made with the command line open in the editor, and the other way round.
