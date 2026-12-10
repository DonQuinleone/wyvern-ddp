# HOFA CD-Burn.DDP.Master feature inventory

Reference application: HOFA CD-Burn.DDP.Master PRO 2.5.11 (macOS universal build, bundle `com.hofa.CDBurnDDPMaster`, JUCE 7.0.12). Observed on 2026-12-10.

Every feature below carries an ID (for example `EXP-03`) that matches [feature-checklist.md](feature-checklist.md). Screenshots are in [screenshots/](screenshots/); the user's name and e-mail address are blacked out where HOFA displayed them.

## Method and guardrails

- **UI walk**: every menu, submenu, settings tab, dialog and the main window were opened in the running app. A test project was built from generated audio, given metadata, exported to DDP, saved, re-imported and exported to CSV.
- **Static analysis**: strings, linked frameworks and bundle resources of the arm64 slice were inspected with REA and standard tools ([notes/rea-static.md](notes/rea-static.md)). No code was copied; behaviour is described in our own words. REA's Hopper backend timed out, so there is no decompilation; static findings are inferred from strings and are marked as such.
- **Test material**: [test-audio/](test-audio/) holds eight generated files: four 44.1 kHz/16-bit stereo WAVs (tones, pink noise, tremolo), a 96 kHz/24-bit WAV, a 48 kHz mono WAV, a FLAC and an AIFF. HOFA added two `_converted_to_44100_Hz.wav` copies when importing the non-44.1 kHz files.
- **Reference outputs**: [hofa-exports/](hofa-exports/) holds HOFA's DDP image of the test project, its PQ sheet and the project file `wyvern-reference.hofacd`; `hofa-exports.zip` is HOFA's optional zip of the DDP; `hofa-exports.csv` is the table export.
- **Guardrails kept**: no disc was burnt (no writer is attached; the burn dialog was opened and closed). No existing project was opened or overwritten. HOFA's settings file (`~/Library/HOFA/Presets/CD-Burn.DDP.Master_App/settings_PRO.xml`) was last written at app launch, before the walk. The Help > Show Tooltips flag was switched on briefly and restored to its original value (`tooltips.cfg` reads `DISABLED`). The only other change is macOS's own file-dialog state (last folder, panel size) in the app's `.plist`.
- **Left open in HOFA**: three unsaved project tabs (the reference project with Vinyl toggled on and off, the re-imported DDP, and a project of the converted files). Close them without saving.

## 1. Main window

![Main window with the test project](screenshots/20-main-window-tracks-metadata.jpg)

| ID | Feature | Where | What it does and options | Screenshot |
| --- | --- | --- | --- | --- |
| WIN-01 | Undo and redo | Toolbar, far left | Undo and redo every edit (also Edit menu, ⌘Z / ⌘Y). | 01 |
| WIN-02 | Edit mode | Toolbar "Mode" | Click cycles **Slide** (clips move freely, Snap toggle shown) and **Insert** (moving or deleting closes and opens gaps; Snap hidden). | 20, 26 |
| WIN-03 | Snap | Toolbar | Magnetic snapping of clips and markers, shown in Slide mode only. | 20 |
| WIN-04 | Default pause | Toolbar "Default Pause: 2.000 s" | Click opens an inline editor in CD frames (150 frames = 2.000 s) for the gap inserted between clips on import. Mirrors the Global setting. | 27 |
| WIN-05 | Project path title | Toolbar centre | Shows `* Project: <path> *`; asterisks mark unsaved changes. | 42 |
| WIN-06 | Vinyl mode toggle | Toolbar "Vinyl" | Adds a Vinyl side row ("A Vinyl") to the table and a "Side A" lane above the clips; enables vinyl side markers, vinyl exports and the vinyl PDF. | 52 |
| WIN-07 | Project sample rate | Toolbar "44100 Hz" | Menu of 32000, 44100, 48000, 88200, 96000, 176400, 192000, 352800 and 384000 Hz. Higher rates are rendered and converted to 44.1 kHz on export (render cache). | 53 |
| WIN-08 | Help button | Toolbar "?" | Same items as the Help menu. | 54 |
| WIN-09 | Project tabs | Tab bar | Several projects open at once, each tab closable (x); "+" creates a new project; tabs are restored on next start (setting). | 56 |
| WIN-10 | Track table | Upper pane | One row per marker: track Start, Pregap, Index n, End; then an Album row. Columns: delete, save track, Move, Track, Index, CD Time, Duration, UPC/EAN, ISRC, Track Title, Album Title, Track Artist, Album Artist, Track Songwriter, Album Songwriter, Track Composer, Album Composer, Track Arranger, Album Arranger, Track Message, Album Message, Album Genre. Columns can be reordered; the order is saved per project. | 20, 25 |
| WIN-11 | Inline cell editing | Track table | Double-click (or right-click) a cell to edit. Album-level values typed on the Album row propagate to every track row. Validation runs on commit (see section 10). | 20 |
| WIN-12 | Fill-down per column | Column header, double-chevron button | Copies the first track's value to all tracks. For ISRC it auto-increments the designation code (GBXYZ2600001 → …0004). | 31 |
| WIN-13 | Column copy button | Column header, page button | Copies the column (static analysis: "Copy Column to Clipboard"/"Copy to All Tracks"). No visible effect in the walk. | 20 |
| WIN-14 | Per-row delete and save | First two columns | Bin deletes the marker; disk icon saves that track as an audio file. | 20 |
| WIN-15 | Move marker | "Move" column arrows | Moves a pregap or index marker to the neighbouring clip boundary. | 24 |
| WIN-16 | CD-Text shift | Per-row "↓ Text ↑" control (end of table) | Moves a track's CD-Text and ISRC to the next or previous track (static: "Move down/up CD-Text and ISRC info"). | 25, 56 |
| WIN-17 | Marker buttons | Below table | **Add Track Start**, **Set Track End**, **Add Subindex** at the playback position. | 24 |
| WIN-18 | Cover picture | "Drop Cover Picture Here" well | Drop a JPG/PNG (CMYK refused) used in ID3/Vorbis tags, itmsp and the PQ sheet. Also File > Import > Import Cover Picture / Remove Cover Picture. | 20 |
| WIN-19 | Transport | Below table | Previous marker, Play, Cycle (loop), Track-transition playback (T▸, plays the end of one track into the start of the next), Stop, Next marker. Space starts and stops. | 20 |
| WIN-20 | Time displays | Transport panel | Current track number and Track time, CD time; click toggles elapsed or remaining. | 20 |
| WIN-21 | Loudness and level meters | Meter panel | Peak/hold bars with dB scale, LUFS (momentary or short-term), integrated LUFS and LRA readouts, true-peak indicator (TP on/off), goniometer with M/S/L/R. | 20 |
| WIN-22 | Action buttons | Right of meters | **Burn CD**, **Write DDP**, **Export** (see sections 4 and 8). | 20 |
| WIN-23 | Monitor volume | Far right | Playback volume slider with mute speaker icon and dB readout. | 20 |
| WIN-24 | Wave editor | Lower pane | Timeline ruler, numbered track-start flags (01, 02…), pregap and index markers, CD-End marker, playhead. Clips show file name, gain handle (dB label) and fade handles; multiple editor tracks (lanes 1, 2, "+" adds one) with M (mute). Overlapping clips cross-fade. | 20, 24 |
| WIN-25 | Wave zoom | Wave editor | Keys g/h, magnifier buttons and zoom slider; vertical zoom +/-. | 20 |
| WIN-26 | Clip, track and master plugin panels | Side tabs of the wave editor | Clip Plugins (left), Track Plugins (per lane: Select Plugin, Chain Presets), Master Plugins (right). Hosts AU and VST3. | 50, 51 |
| WIN-27 | Status bar | Bottom | Product, version, update notice ("Update to: V2.5.14"), licence holder. | 01 |
| WIN-28 | Drag and drop import | Wave editor ("Drop your audio files here") | Drop audio files to import them. | 01 |

## 2. Menus

| ID | Menu item | Shortcut | What it does | Screenshot |
| --- | --- | --- | --- | --- |
| MNU-01 | App menu: Services, Hide, Hide Others, Show All, Quit, Quit and Keep Windows | ⌘H, ⌥⌘H, ⌘Q | Standard macOS. | 07 |
| MNU-02 | File > Create New Project… | ⌘N | Opens a new, empty project tab. | 02 |
| MNU-03 | File > Open Project… | ⌘O | Opens a `.hofacd` project. | 02 |
| MNU-04 | File > Recent Projects | | Submenu of recent projects. | 02 |
| MNU-05 | File > Close Project | ⌘W | Closes the current tab. | 02 |
| MNU-06 | File > Save Project… / Save Project As… | ⌘S / ⇧⌘S | Saves the `.hofacd` XML project. | 02 |
| MNU-07 | File > Save Project Backup to Folder… | | Copies the project and all its audio into an empty folder. | 02 |
| MNU-08 | File > Import > Import CD-A… | | Reads an audio CD from a drive into a DDP image or project. | 04 |
| MNU-09 | File > Import > Import DDP Image… | | Opens a DDP folder as a new project, verifying MD5 checksums first. | 04, 55, 56 |
| MNU-10 | File > Import > Import .cue File… | | Imports a cue sheet and its audio. | 04 |
| MNU-11 | File > Import > Import Audio Files… | ⌘I | Imports audio files as clips and tracks. | 04, 19 |
| MNU-12 | File > Import > Import Cover Picture… / Remove Cover Picture | | Sets or clears the cover image. | 04 |
| MNU-13 | File > Export > Burn CD… | ⇧⌘C | Burn dialog. | 03b, 44 |
| MNU-14 | File > Export > Export DDP Image… | ⇧⌘D | Write DDP dialog. | 03b, 40 |
| MNU-15 | File > Export > Save All Tracks as Audio Files… | | One file per track, using Track Export settings. | 03b, 48 |
| MNU-16 | File > Export > Save All Tracks as Single Audio File… | | One continuous file of the whole CD. | 03b |
| MNU-17 | File > Export > Save All Vinyl Sides as Audio Files… | | One file per vinyl side (Vinyl mode only). | 03b |
| MNU-18 | File > Export > Prepare itmsp Package (for Apple iTunes Store)… | | Builds an iTunes Producer package. | 03b, 46, 47 |
| MNU-19 | File > Export > Save CD Tracklist (PQ-Sheet) as PDF File… | | PDF PQ sheet. | 03b, 60 |
| MNU-20 | File > Export > Save Vinyl Tracklist as PDF File… | | PDF vinyl tracklist (Vinyl mode only). | 03b |
| MNU-21 | File > Export > Save Table as CSV file… | | CSV of the track table. | 03b |
| MNU-22 | File > Export > Create Render Cache / Discard Render Cache | | Pre-renders plugins and sample-rate conversion to a cache file used by exports. | 03b |
| MNU-23 | File > Multisession > Create ISO File for Multisession CD… | | Builds the CD-ROM (data) session from a folder (ISO-9660/Joliet or UDF). | 05 |
| MNU-24 | File > Multisession > Import ISO File… / Export ISO File… / Remove CD-ROM Part | | Manages the data session of an Enhanced CD. | 05 |
| MNU-25 | Edit > Undo / Redo | ⌘Z / ⌘Y | | 08 |
| MNU-26 | Edit > Select All Clips / Copy Selected Clips / Paste Copied Clips | ⌘A / ⌘C / ⌘V | Clip clipboard. | 08 |
| MNU-27 | Edit > Slice Clips at Current Position | ⌥S | Splits clips at the playhead. | 08 |
| MNU-28 | Edit > Slice Clips and Add Track Start Marker | ⌃⌥S | Splits and starts a new track. | 08 |
| MNU-29 | Edit > Slice All Clips at Markers | | Splits clips at every marker. | 08 |
| MNU-30 | Edit > Normalize Selected Clips | | Normalise dialog (peak or true peak; relative, original or per clip). | 08 |
| MNU-31 | Edit > Find Peaks in Mix | | Lists the highest peaks and true peaks with times. | 08 |
| MNU-32 | Edit > Run Pause Detection… | | Pause detection dialog. | 08, 49 |
| MNU-33 | Settings > Global … Audio Playback | ⌘, (Global) | Opens the Settings window on that tab. | 06 |
| MNU-34 | Help > Show Tooltips | | Toggles hover help. | 09 |
| MNU-35 | Help > Open Manual | | Opens the PDF manual. | 09 |
| MNU-36 | Help > Check for Updates | | Update submenu. | 09 |

## 3. Context menus

| ID | Where | Items | Screenshot |
| --- | --- | --- | --- |
| CTX-01 | Right-click a clip | Mute; Reset Level; Copy; Delete … (Selected Clips and Related Markers (Del), Selected Clips Only (⇧Del), Selected Clips and Related Markers and Close Gaps (⌘Del), "Show Options Dialog When Pressing Del" toggle); Slice Clip At Playback Position Pointer; Slice Clip and Add Track Start Marker; Move Up/Down One Track; Show Audio File in Finder; Replace Audio File… | 21, 22 |
| CTX-02 | Right-click the marker lane | Start New CD Here; Glue With Next CD; Glue With Previous CD (multi-CD projects with a CD Number per disc) | 23 |
| CTX-03 | Right-click a table cell | Starts editing that cell. | 20 |
| CTX-04 | Fade handles (static analysis) | Six fade curve types. | n/a |

## 4. Dialogs

| ID | Dialog | Opened from | Options and behaviour | Screenshot |
| --- | --- | --- | --- | --- |
| DLG-01 | Import Audio Files | ⌘I | Standard open panel; WAV, AIFF, FLAC (and per static analysis Ogg, MP3) selectable; multi-select. | 19 |
| DLG-02 | Sample-rate mismatch | Import of a non-project-rate file | "Set Project Sample Rate to N Hz", "Convert Audio File to 44100 Hz", Cancel, and "Convert All Following Files Also". Conversion writes `<name>_converted_to_44100_Hz.wav` next to the source. | 57, 58 |
| DLG-03 | Mono import | Import of a mono file | Governed by the Import setting (to both channels, left or right; stereo file pairs). The test mono file went to both channels without a prompt. | 58 |
| DLG-04 | Write DDP | Write DDP button, ⇧⌘D | Destination folder (path field with chooser), Create Additional Zip File, Start Playback When Finished, progress bar, Start/Close. Success message names the folder. | 40, 41 |
| DLG-05 | Burn CD | Burn CD button, ⇧⌘C | First a CD-Text notice (with "Show Manual" and "Do Not Show This Message Again"); then CD Writer, Eject, CD Write Speed, Number of Copies, Start Playback When Finished, progress, Start/Close. No simulate or verify option. | 43, 44 |
| DLG-06 | Export | Export button | Buttons for Save All Tracks as Audio Files, Save All Tracks as Single Audio File, Save All Vinyl Sides as Audio Files, Prepare itmsp Package, Save CD Tracklist (PQ-Sheet) as PDF, Save Vinyl Tracklist as PDF. | 45 |
| DLG-07 | itmsp explainer and settings | Export > Prepare itmsp Package | Explainer, then Sample Rate, Bit Depth, Provider Shortname (required), Label Name (optional), Always Use the Current Date as Original Release Date. | 46, 47 |
| DLG-08 | Track export destination | Save All Tracks as Audio Files | Folder chooser; format and naming come from Settings > Track Export (optionally shown every time). | 48 |
| DLG-09 | Pause detection | Edit > Run Pause Detection | Threshold (dB, default -72), Minimum Pause Length (frames, default 75 = 1 s), Ignore Pauses When Resulting Tracks Will Be Shorter Than (min:sec, default 02:30), Do Not Ignore Pauses Longer Than (frames, default 375 = 5 s), Create Pregap Markers at Beginning of Pauses, Keep CD-Text, ISRC and UPC/EAN. Warns it replaces the track list. | 49 |
| DLG-10 | DDP import check | Import DDP Image | Reports "All MD5 checksums in this DDP are OK" (or per-file mismatch), then opens the image as a project. | 55, 56 |
| DLG-11 | Validation warnings | Table edits | Invalid ISRC (explains the 12-character structure); invalid UPC/EAN. | 30, 32 |
| DLG-12 | Save Project / Save CSV | ⇧⌘S, Export > CSV | Standard save panels. | 42 |
| DLG-13 | Normalise (static) | Edit > Normalize Selected Clips | Target peak level; Peak or True Peak; relative to current levels, to original file levels, or each clip separately. | n/a |
| DLG-14 | Find Peaks (static) | Edit > Find Peaks in Mix | Table of time, peak level and true-peak level. | n/a |
| DLG-15 | Import CD-A (static) | File > Import | CD reader, destination folder (default `CD-Import_<date>`), create subfolder. | n/a |

## 5. Preferences (Settings window)

The window has nine tabs and OK/Cancel. All were viewed and cancelled.

| ID | Tab | Options (defaults as seen) | Screenshot |
| --- | --- | --- | --- |
| PRF-01 | Global | Restore Project Tabs on Application Start (on); Default Pause Between Clips 150 frames = 2.000 s; Marker distances: Before First Track 32 frames (0.427 s), Before Track 15 (0.200 s), After Track 3 (0.040 s), After Last Track 60 (0.800 s); Create Render Cache Before Export (on) with Only If Plugins or Higher Sample Rates Are Used (on) and Allow Using External Sample Rate Conversion (off); Normalize Render Cache by Default (off) to True Peak/Peak -1.0 dB; Use Project Folder (off); Shortkeys (see section 6) with Reset to Default. | 10 |
| PRF-02 | Display | Language (English; German, Japanese per static analysis); Time Display (min:sec.ms; min:sec:frames); Maximum Length of Vinyl Sides 22:00; Meter Display Settings: Peak, Hold, EBU, LRA (all on), Detect True Peaks (off), EBU Mode (Momentary/Short Term), EBU Scale (LUFS 9, LU 9, LUFS 18, LU 18), Run Int. EBU & LRA (on), Show Goniometer with Gonio Peak, Peak Hold, Energy (on), Show Correlation (off). | 11 |
| PRF-03 | Project | Sample Rate 44100 Hz with Save as Default/Reset; Show Vinyl Markers (off); Maximum CD Time 79:48 (default) or longer; CD-Text Language English/European (ISO 8859-1) or Japanese (Shift-JIS) with Save as Default/Reset; Allow "Hidden Track" (off); Dither for 16-bit and for 24-bit export, each: Dither Enabled (on), Dither Type (Internal Dither or a plugin), No Dither When Signal Already 16/24 bit (on), No Dither During Silence (on), Dither Plugin selector, Save as Default/Reset. | 12 |
| PRF-04 | Metadata | Table of tags with a tick to show the column in the project and the mapping per format: UPC/EAN (CD-Text Red Book), ISRC (Red Book, ID3 TSRC, BWF aXML, Vorbis ISRC), Album/Track Title, Album/Track Artist, Songwriter, Composer, Arranger, Message, Album Genre (CD-Text), plus extended tags for file exports only: Genre, Mood, Content Group Description, Subtitle, Conductor, Remixer, Publisher, Copyright, Year, Tempo, Initial Key, Lyricist, Lyrics, Language, Original Album, Original File, Original Lyricist, Original Performer. ID3v2, RIFF INFO and Vorbis Comment keys are shown per tag. Save as Default/Reset. | 13, 13b |
| PRF-05 | Import | Create New Audio Editor Track for Each File (off); Show Sorting Dialog When Importing Multiple Audio Files (off); Use Filenames for Track Titles (on) with Remove Leading Numbers (on), Replace Underscores by Spaces (on), Convert to Title Case (off); Create CD Tracks from Markers in Audio Files (Ask Every Time / Always / Never); Import Mono Files (to Both Channels / Left / Right) with Use Stereo File Pairs (on). | 14 |
| PRF-06 | Plugins | Plugin Selection sort (by name, manufacturer, category); Installed Plugins list (Active, Name, Manufacturer, Interface AU/VST3, Category, Version); "Drag Here to Check and Activate"; Unchecked and Not Usable Plugins list (Name, Interface, State, Path); Scan for New Plugins on Each Start (on); Rescan All Plugins. | 15 |
| PRF-07 | DDP Export | File Name for PDF CD Tracklist / PQ-Sheet (PQ-Sheet.pdf, Reset); Header Logo for the PDF (Load/Remove Image, Logo Height 25); Custom Info Text for the PDF ("Prepared by: …"); File Name for MD5 File (MD5_CHECKSUM.MD5, Reset). | 16 |
| PRF-08 | Track Export | Audio File Format (Wave; AIFF, FLAC, Ogg Vorbis, MP3, raw per static analysis) with Quality; Sample Rate; Bit Depth; Include Pregap of Track (off); Include Pregap of Following Track (on); Write Metadata to RIFF INFO (on); Write ISRC to BWAV aXML (on); Write ID3 tags in WAV, AIFF and MP3 (on); Vorbis Comments in FLAC/Ogg (on); Include Cover Picture in tags (on); Format for Filenames builder (drag tokens: Separator, Project Name, Sample Rate, Bit Depth, Project Track Number, CD Number, CD Track Number with digit count, UPC/EAN, ISRC, Album Title and more) with live preview; Create Subfolder from Project Name (off); Show This Window Every Time When Saving a Track (off). | 17 |
| PRF-09 | Audio Playback | Audio Device; Sample Rate (Hz); Bit Depth (16 bit with dither if enabled, 24, 32); Buffer Size (512); Use Multithreading in Audio Mixer (on); Track Transition Playback times: Before Track End 750 frames (10 s), After Track Start 750 frames (10 s), Pregap Times Included (off); Auto Cycle Range start and end (5.0 s either side of the playhead). | 18 |

## 6. Keyboard shortcuts

Single-key shortcuts act in the wave editor and are configurable in Settings > Global > Shortkeys (defaults shown).

| ID | Key | Action | Source |
| --- | --- | --- | --- |
| KEY-01 | g / h | Zoom wave display out / in | Settings, observed |
| KEY-02 | , / . | Open or close Track / Master plugin panel | Settings, observed |
| KEY-03 | t | Add Track Start | Settings |
| KEY-04 | e | Set Track End | Settings |
| KEY-05 | i | Add Subindex | Settings |
| KEY-06 | m | Mute or unmute selected clips | Observed |
| KEY-07 | Space; Enter; keypad 0 | Play/stop; play; stop (Shift at stop returns to start position) | Static (tooltips) |
| KEY-08 | Del; ⇧Del; ⌘Del | Delete clips and related markers; clips only; clips, markers and close gaps | Clip menu |
| KEY-09 | ← / → | Move selected clip by a set amount | Static |
| KEY-10 | ⌘N, ⌘O, ⌘W, ⌘S, ⇧⌘S, ⌘I, ⇧⌘C, ⇧⌘D, ⌘Z, ⌘Y, ⌘A, ⌘C, ⌘V, ⌥S, ⌃⌥S, ⌘, | Menu commands (section 2) | Menus |

Hazard observed: typing into a cell that failed to enter edit mode sends the letters to these single-key shortcuts (the walk muted every clip this way). Wyvern should not bind unmodified letters globally.

## 7. Import formats and options

| ID | Format | Behaviour |
| --- | --- | --- |
| IMP-01 | WAV / BWF | 16/24-bit, any rate; non-project rates prompt for conversion (DLG-02). |
| IMP-02 | AIFF | As WAV. |
| IMP-03 | FLAC | Imported directly. |
| IMP-04 | Ogg Vorbis, MP3 | Accepted per static analysis (not tested). |
| IMP-05 | Mono files | To both channels, left or right; stereo file pairs (L/R files) merged. |
| IMP-06 | Markers in audio files | Cue chunks can create CD tracks (Ask / Always / Never). |
| IMP-07 | Track titles from file names | Strip leading numbers, underscores to spaces, title case. Quirk: "01-tone…" became "-tone…" (the separator is left behind). |
| IMP-08 | DDP image | MD5 check, then all tracks, indexes, pregaps, ISRC, UPC/EAN and CD-Text restored (round trip confirmed). Rejects a first pregap under 2 s (static). |
| IMP-09 | Cue sheet | CATALOG, FILE, TRACK, INDEX, PREGAP, POSTGAP, PERFORMER, SONGWRITER, FLAGS, CDTEXTFILE (static). |
| IMP-10 | Audio CD (CD-A) | Rip from a drive into a DDP image (static; no drive to test). |
| IMP-11 | ISO image | CD-ROM session of a multisession (Enhanced) CD. |
| IMP-12 | Cover picture | JPG/PNG; CMYK refused (static). |
| IMP-13 | Project | `.hofacd` XML (markers in CD frames, tracks with CD-Text and ISRC, clips with file offsets, fades, gain, plugins, dither). |

## 8. Export formats and options

### DDP image (EXP-01)

HOFA wrote **DDP 2.00** with this file set for the 4-track test project:

| File | Size | Content observed |
| --- | --- | --- |
| DDPID | 128 B | `DDP 2.00`, UPC/EAN, media type `CD`, writer name `HOFA CD-Burn.DDP.Master`. |
| DDPMS | 384 B | Three 128-byte map packets: CD-Text stream (`CDTEXT.BIN`, 216 B), PQ stream (`PQDESCR`, 768 B), audio data stream (`IMAGE.DAT`, CD-DA, 6468 sectors from LBA 0). |
| PQDESCR | 768 B | 64-byte entries: lead-in, then per track index 00 and 01 (and 02 for the subindex) with absolute MSF, ISRC on index 01 and UPC/EAN on every entry, then the lead-out (`AA`), which HOFA writes twice. |
| CDTEXT.BIN | 216 B | Raw CD-Text packs with CRC: album and track titles, album performer and track 1 performer, size-information packs. Only non-empty fields are written. |
| IMAGE.DAT | 15,212,736 B | 6468 × 2352-byte sectors, including the 2-second (150-frame) track 1 pregap as silence. |
| MD5_CHECKSUM.MD5 | 216 B | `md5sum`-style lines (`<hash> *<file>`) for all five files. Hashes verified with `md5`. |
| PQ-Sheet.pdf | 3.7 KB | PQ sheet (see EXP-06), written into the DDP folder. |
| `<folder>.zip` | 3.6 MB | Optional zip of the folder, written beside it. |

Options: destination folder, additional zip, start playback when finished; MD5 and PDF file names and PDF logo/info text in Settings > DDP Export. Times in the table are shown relative to track 1 index 01, while the PQ sheet and PQDESCR use absolute CD time including the 2 s pregap.

### Other exports

| ID | Export | Options |
| --- | --- | --- |
| EXP-02 | Tracks as audio files | WAV/BWF, AIFF, FLAC (levels 0/5/8), Ogg Vorbis (64–500 kbps), MP3 (LAME VBR 96–320 kbps), raw; sample rate and bit depth with dither; pregap inclusion; RIFF INFO, BWF aXML ISRC, ID3, Vorbis comments, cover art; filename template; subfolder. |
| EXP-03 | Single audio file of the CD | Same format options, one file. |
| EXP-04 | Vinyl sides as audio files | One file per side. |
| EXP-05 | Single track | Disk icon per row. |
| EXP-06 | PQ sheet PDF | Title, artist, UPC/EAN, creator and date, custom info text, optional logo; table of Track, Index, CD Time, Duration, per-track total, ISRC and CD-Text fields; lead-out. ![PQ sheet](screenshots/60-pq-sheet-pdf.jpg) |
| EXP-07 | Vinyl tracklist PDF | Per side. |
| EXP-08 | CSV of the table | Comma-separated rows mirroring the table (Track, Index, CD Time, Duration, UPC/EAN, ISRC, titles, artists…), trailing comma per line. |
| EXP-09 | itmsp package | Audio files plus `metadata.xml` for iTunes Producer; needs UPC/EAN, provider shortname and cover; sample rate and bit depth; label name; release date option. |
| EXP-10 | Render cache | Pre-rendered mix for plugins or high sample rates; optional normalisation and external SRC. |
| EXP-11 | Multisession ISO | Data session for an Enhanced CD. |
| EXP-12 | Project backup | Project and audio into an empty folder. |
| EXP-13 | Cue/bin | Not available (no evidence in UI or binary). |

## 9. Burning

| ID | Feature | Detail |
| --- | --- | --- |
| BRN-01 | Burn CD | macOS DiscRecording; drive list, Eject, write speed, number of copies (prompts for the next blank), start playback when finished. Passes CD-Text, ISRC, UPC/EAN and SCMS. |
| BRN-02 | Pre-burn notices | CD-Text notice; warnings for tracks under 6 s (padded on macOS), hidden track (not burnable on macOS), audio after CD end, muted clips, media too small, overlength media. |
| BRN-03 | Not offered | No simulate (test write) or verify-after-burn option. |

## 10. Validation rules

| ID | Rule |
| --- | --- |
| VAL-01 | ISRC: 12 characters; 2 letters country, 3 alphanumerics registrant, 2 digits year, 5 digits designation. Dashes are stripped before checking. |
| VAL-02 | UPC/EAN: check digit verified. A 13-digit EAN was accepted; a 12-digit UPC-A with a valid check digit was silently dropped in the walk. |
| VAL-03 | At most 99 tracks and 99 subindexes per track; track length over 4 s; first pregap at least 2 s; CD under 79:48 (optionally 99:00). |
| VAL-04 | No subindex in index 0 or after the last track; no marker before the first track; first track and CD end cannot be removed. |
| VAL-05 | CD-Text limited to ISO 8859-1 or Shift-JIS; warns when CD-Text exists without titles. |
| VAL-06 | Hidden track (audio in track 1's pregap) only when allowed in settings. |

## 11. In the binary but not exposed in this build

These strings exist in the binary but no menu, button or setting in this build reaches them. They belong to other HOFA variants (plugin version, DDP Player Maker, older releases) and are listed only for completeness: Make DDP Player, Make Secure (encrypted) Image, Open in HOFA DDP Player Maker, Create Subfolder Using Date and Time, Exchange Mixdown Audio File, CD Wizard, Colours settings.

## 12. Gaps and quirks Wyvern can improve on

- No live validation: errors appear only as modal dialogs after commit; a UPC-A was dropped without a message.
- Track titles from file names leave a stray leading separator.
- Unmodified single-letter shortcuts fire when a cell edit fails to start.
- The DDP folder also receives the PQ sheet PDF, and HOFA saves its project into whatever folder was last used, so DDP folders get mixed content.
- No simulate or verify for burning; no cue/bin export; no built-in DDP verification of an existing folder short of re-importing it.
- Album metadata is edited on a separate Album row at the bottom of the table, and track and album columns are interleaved, which makes the table very wide.
- Light text on mid-grey and tiny fonts; no light theme; tooltips are off by default.

## 13. Wyvern DDP proposal

**Stack: Rust and Tauri 2, with Svelte 5 and TypeScript.** A pure-Rust core crate (project model, Red Book rules, DDP 2.00 writer, reader and verifier, CD-Text packing, MD5) is headless and fully covered by `cargo test`, with a small CLI for CI. Audio uses symphonia (decode), rubato (resampling), cpal (playback) and ebur128 (loudness). Tauri 2 gives native windows and menus on macOS, Windows and Linux, a small footprint and a capability-based permission model. Burning (M4) uses DiscRecording on macOS and probably cdrdao elsewhere. SwiftUI (macOS only), Electron (heavy) and Qt (licensing, C++) were rejected.

| Milestone | Delivers | Done when |
| --- | --- | --- |
| M1 DDP engine | Core crate, audio import and conversion, DDP writer, reader and verifier, CLI | Unit and golden tests pass; Wyvern reads HOFA's reference DDP and writes an equivalent one |
| M2 Editor UI | Table, timeline, clips, markers, playback, meters, settings, themes | Test album built end to end in the app, both themes checked |
| M3 Export and validation | PQ PDF, audio exports, CSV, cue, zip, normalise, pause detection, live validation | Output verified in independent players |
| M4 Burning | Burn, simulate, verify on macOS | A test disc burnt (by you) and read back |

**Verification**: golden tests against the structure of HOFA's reference export and round trips through Wyvern's reader; independent checks in HOFA DDP Player V2 (free, installed) and ddpinfo from ddptools (free, MacPorts); no open-source DDP player exists, so images are also converted to cue/bin and checked with libcdio. See [notes/ddp-verifiers.md](notes/ddp-verifiers.md).

**Repository hygiene**: HOFA's PQ sheet, zip and project in `hofa-exports/` contain your name and absolute paths and will never be committed.
