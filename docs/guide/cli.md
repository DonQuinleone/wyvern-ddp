# Command-line tool

The `wyvern` command builds and checks DDP images without the editor, for scripts and batch work. Build it from source:

```bash
cargo install --path crates/wyvern-cli
```

| Command | What it does |
| --- | --- |
| `wyvern new <project> <audio>... [--title] [--performer] [--upc]` | Creates a project with one track per audio file. `--upc` takes a UPC-A or EAN-13 barcode. |
| `wyvern validate <project>` | Checks a project against the Red Book rules. |
| `wyvern build <project> <out> [--overwrite]` | Renders a DDP 2.00 fileset. A multi-CD project gets one per CD, in folders named after `out` with " CD1", " CD2" and so on. |
| `wyvern verify <ddp>` | Verifies structure, PQ, CD-Text and checksums. |
| `wyvern info <ddp> [--json]` | Prints the PQ listing and CD-Text, or JSON for other tools. |

Example:

```bash
wyvern new album.wyvern one.wav two.flac --title "Harbour Lights" --performer "The Example Ensemble" --upc 4006381333931
wyvern build album.wyvern album-ddp
wyvern verify album-ddp
```

Projects made on the command line open in the editor, and the other way round.
