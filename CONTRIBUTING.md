# Contributing to Wyvern DDP

Thanks for helping. This page covers building from source, the checks a change must pass, and how releases are made.

## Ways to help

- **Report a bug** with the [bug report form](https://github.com/DonQuinleone/wyvern-ddp/issues/new?template=bug_report.yml). A DDP image or project that shows the problem helps most.
- **Suggest a feature** with the [feature request form](https://github.com/DonQuinleone/wyvern-ddp/issues/new?template=feature_request.yml).
- **Send a pull request.** For anything larger than a small fix, open an issue first so we can agree the approach.

## Project layout

| Path | What it is |
| --- | --- |
| `crates/wyvern-core` | The engine: project model, audio import and conversion, mixing, Red Book validation, DDP 2.00 writer, reader and verifier, exports. |
| `crates/wyvern-cli` | The `wyvern` command-line tool. |
| `app` | The desktop editor: a Tauri 2 backend (`app/src-tauri`) and a Svelte 5 frontend (`app/src`). |
| `docs` | The documentation site (VitePress). Its guide pages are also the in-app manual. |
| `licenses` | Wyvern's third-party licences and the configuration that generates them. |

## Building from source

You need [Rust](https://rustup.rs) (stable), [Node](https://nodejs.org) 26 or later and [pnpm](https://pnpm.io) 10.

On Linux, install the WebKitGTK and ALSA development packages first. On Debian or Ubuntu:

```bash
sudo apt-get install libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev libssl-dev libasound2-dev
```

Install the frontend packages:

```bash
pnpm --dir app install
```

Run the editor with live reload:

```bash
pnpm --dir app tauri dev
```

Build the installable app; the packages land in `target/release/bundle`:

```bash
pnpm --dir app tauri build
```

Run the documentation site locally:

```bash
pnpm --dir docs install && pnpm --dir docs dev
```

## Checks

CI runs these on every pull request, and they must pass before a merge:

```bash
cargo fmt --all --check
```

```bash
cargo clippy --workspace --all-targets -- -D warnings
```

```bash
cargo test --workspace
```

```bash
pnpm --dir app check
```

```bash
pnpm --dir docs build
```

The DDP tests compare Wyvern's PQ descriptor, map stream and CD-Text byte for byte against filesets written by two independent tools (`crates/wyvern-core/tests/fixtures`), and the end-to-end tests check that untouched 16-bit audio reaches `IMAGE.DAT` bit for bit. Changes to the DDP writer need a test that would have caught the bug.

## Pull requests

- Keep a pull request to one change. Describe what it does, why, and how you tested it.
- Write commit titles as one plain sentence saying what the commit does, such as "Keep the ISRC when shifting CD-Text".
- Write documentation and interface text in British English and sentence case.
- Update the guide in `docs/guide` when behaviour changes.

## Licences

Wyvern DDP is MIT-licensed, and by contributing you agree to license your work under the same terms.

When you add or update a dependency, regenerate the third-party licences (needs [cargo-about](https://github.com/EmbarkStudios/cargo-about)); the release workflow does this too:

```bash
scripts/third-party-licenses.sh
```

## Releases

Maintainers release by pushing a signed tag:

```bash
git tag -s v0.2.0 -m "Wyvern DDP 0.2.0" && git push origin v0.2.0
```

The release workflow creates a GitHub pre-release with the notes in `.github/release-notes.md` and attaches builds for macOS (universal), Windows and Linux. MP3 export links LAME statically, so the source archives GitHub attaches to every release must stay complete.
