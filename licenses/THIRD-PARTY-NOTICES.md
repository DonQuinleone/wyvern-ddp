# Third-party notices

The licences of every Rust crate, JavaScript package and font built into Wyvern DDP are in `THIRD-PARTY-LICENSES.md`, generated from the lockfiles for each release. The notes below cover LAME, whose licence asks for more than a notice.

## LAME

Wyvern DDP encodes MP3 with LAME 4.0, built from source by the `mp3lame-sys` crate (version 0.2.0) and linked into the application. LAME is licensed under the GNU Library General Public License, version 2 (`LAME-COPYING.txt`). The `mp3lame-sys` bindings are licensed under the GNU Lesser General Public License, version 3 (`mp3lame-sys-LICENSE.txt`).

Wyvern DDP itself is open source under the MIT licence (`LICENSE`). Its complete source, with `Cargo.lock` pinning the exact LAME source it is built from, accompanies every binary release, so you can modify LAME and rebuild or relink Wyvern DDP against your version. LAME's upstream source is at https://lame.sourceforge.io.
