# DDP verifiers and players for macOS (research, 2026-12-10)

Scope: read-only research. Nothing was downloaded or installed. Items marked "unverified" were not confirmed on macOS arm64 or macOS 26.

Tool note: the Exa search tool returned HTTP 401 (no EXA_API_KEY), so all searching used WebSearch and WebFetch. The ddp.andreasruge.de homepage returned an expired-certificate error, so its content was not read directly.

## Ranked summary

1. **ddptools / DDP Mastering Tools (Andreas Ruge)**. The only scriptable CLI found that reads DDP images and checks MD5/CRC32. Best for CI if it runs on arm64 and its licence is acceptable. Licence and arm64 support are both unresolved.
2. **HOFA DDP Player V2**. Paid, and the best-documented manual checker. Shows CD-Text, UPC/EAN and ISRC and validates MD5. It does not advertise PQ, indexes or pregaps.
3. **Sonoris DDP Creator Standard / Pro**. Paid and the most complete authoring-side tool (PQ editing, ISRC, MCN, CD-Text, MD5 checker, Red Book check on Standard). Mac support is contradictory across listings. GUI only, as far as found.
4. **Steinberg DDP Player**. Free, and claimed to be licence-free in a search snippet. Not verified: the vendor page redirected to a download index that did not list it. Feature set unknown.
5. **Sonoris DDP Player (free)**. Shows CD-Text, ISRC and track numbering and spacing. No PQ, UPC or MD5 documented. Mac version is listed as "not verified" and it is an iPad-first app.
6. **HOFA CD-Burn.DDP.Master LE ($69.99)** and **WaveLab's "Verify DDP checksums"** (7.2.1+, File > Import > Audio DDP Image). Paid, GUI, MD5 checking; not evaluated further.

## Candidates

### 1. ddptools / DDP Mastering Tools (ddpinfo, cue2ddp, ddpmaster)
- URL: http://ddp.andreasruge.de (expired certificate at fetch time). MacPorts: https://ports.macports.org/port/ddptools/
- Licence: unclear. A December 2011 article says the legal status is "quite unclear" and source code is not available. A 2012 announcement calls it freeware, not open source. Do not vendor it.
- Price: free.
- Platforms: Linux, Windows and Darwin per the 2011 article, with 32-bit builds. The MacPorts port is version 1.1. arm64 unverified.
- Install: `sudo port install ddptools` (MacPorts). No Homebrew formula found (the formulae.brew.sh API returned 404; treat as unconfirmed).
- Verifies: ddpinfo displays and checks DDP images and can check MD5 and CRC32 files. The gist cited in search describes verifying a rendered DDP folder. PQ, CD-Text, ISRC, UPC and pregap detail are not confirmed; ddpinfo is said to inspect metadata.
- Last release: 1.1 on MacPorts. The port was updated about 2 years 5 months ago per the MacPorts stats page. Upstream date unknown.
- Scriptable for CI: yes, it is a CLI.
- Caveat: licence, arm64 and maintenance are all open questions. Verify with `ddpinfo --help` before relying on it.

### 2. HOFA DDP Player V2 (Mac App Store, id1288503506)
- URL: https://apps.apple.com/us/app/hofa-ddp-player-v2/id1288503506?mt=12
- Licence: proprietary. Price $12.99, plus a $4.99 "CD Burning & Track Export" in-app purchase.
- Platforms: macOS 10.13 or later (the description says 10.7; the metadata conflicts). Native Apple silicon since 2.0.6.
- Install: Mac App Store.
- Verifies: plays DDP images; shows CD-Text, UPC/EAN and ISRC; Japanese CD-Text; multisession; validates MD5 checksums. PQ, indexes, pregaps and track list not mentioned in the store copy.
- Last release: 2.0.8, 27 November 2024.
- Scriptable: no.
- Caveat: confirm PQ and pregap display in a trial before relying on it.

### 3. Sonoris DDP Creator Standard and Pro
- URL: not confirmed (vendor site not fetched; resellers used for price, e.g. https://www.bestservice.com/ddp_creator_pro.html)
- Licence: proprietary. Resellers list Standard at about $259 and Pro at about $359 (Best Service). Prices vary by retailer; confirm with Sonoris.
- Platforms: conflicting. Softpedia says Mac OS X 10.5+ (Intel only). Equipboard says 10.11+. Best Service says 10.7+ 64-bit Intel. arm64 unverified.
- Verifies: Standard edits PQ points, ISRC, MCN and CD-Text, exports DDP, CUE and CD, prints a PQ sheet, and runs a Red Book compliance check. Both versions create and check MD5 files. Pro can edit CD-Text, ISRC and MCN in an existing DDP without rewriting the image, and reads ISRC from WAV (MPG/EBU).
- Scriptable: not found.
- Caveat: good for authoring and cross-checking; compatibility with macOS 26 needs a demo.

### 4. Steinberg DDP Player
- URL: https://o.steinberg.net/en/support/content_and_accessories/ddp_player.html (redirects to a download index; the DDP Player entry was not found there).
- Licence: a search snippet says "license-free". Unverified.
- Price: free, per the snippet. Unverified.
- Platforms: the snippet lists macOS 10.15 to 15. macOS 26 and arm64 unverified.
- Verifies: unknown beyond import and playback of WaveLab-created DDPs.
- Scriptable: no.

### 5. Sonoris DDP Player (free, Pieter Stenekes)
- URL: https://apps.apple.com/app/id997565364
- Licence: free. Requires a serial number for the desktop version of the Sonoris DDP Player or DDP Creator.
- Platforms: listed as macOS 11+ and Apple M1 or later, but also "Designed for iPad. Not verified for macOS."
- Verifies: CD-Text, ISRC, track numbering and spacing. No PQ, UPC or MD5 documented.
- Last release: 1.0.10, dated 03/12/2025 (format ambiguous).
- Scriptable: no.

### 6. Others
- **HOFA DDP Player Maker V2**: builds a standalone player tied to one DDP image. Not a verifier.
- **HOFA CD-Burn.DDP.Master LE ($69.99)**: imports and exports DDP, macOS 11+ per update notes. Not evaluated.
- **DropHash** (linked from Pure Music's guide): generates MD5 for a DDP folder. GUI only; no CLI or verification workflow.
- **Triumph / Audiofile**: no DDP verification information found.

## Not found
- No open-source DDP parser or validator on GitHub mentioning DDPMS, DDPID, PQDESCR or IMAGE.DAT. The searches returned unrelated projects (PyTorch DDP, PDS, DirectDraw Surface).
- No ddp2wav tool found.
- No Homebrew formula for ddptools, ddpinfo or ddpmaster.

## Licensing constraint for the build
DCA's page states the DDP specification (including DDP 2.0) is supplied only after a signed licence agreement is returned to DCA Sales. The licence has no fee, but the page does not say whether third-party tools may be built from the spec. Read the licence PDF before writing a parser or verifier, and before shipping one.

## Recommended next steps (for Josh to decide)
- Install ddptools on an Apple silicon Mac and test `ddpinfo` against a known-good image, if the licence allows internal use. This needs your approval because it is a download.
- Trial HOFA DDP Player V2 on a sample image and check for PQ and pregap display.
- Ask DCA Sales for the DDP licence PDF before designing a native verifier.
