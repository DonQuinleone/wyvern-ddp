# Writing and verifying a DDP image

## Write an image

The status bar must show no errors; the dialog lists them and stays disabled while one remains. Warnings do not block the write.

<Shot name="write-ddp" alt="The Write DDP image dialog with folder name, location and options" />

1. Choose **File > Write DDP Image** (Cmd Shift D), or press **Write DDP** on the toolbar.
2. Set the folder name (default: the album title followed by "DDP") and where to save it. If the folder holds files, you are asked before they are replaced.
3. Choose the options below, then press **Write DDP image**.

| Option | Effect |
| --- | --- |
| Save a PQ sheet PDF beside it | Writes "name PQ sheet.pdf" next to the folder |
| Pack it into a ZIP file for upload | Writes "name.zip" next to the folder |
| Read it back and verify the checksums | Opens a report after writing |

Defaults for these, and for starting playback from the start of the disc after writing, are in **Wyvern DDP > Settings > DDP and PQ sheet**.

The folder holds `DDPID`, `DDPMS`, `PQDESCR`, `IMAGE.DAT`, `CDTEXT.BIN` (when CD-Text is present) and a checksum file, `CHECKSUM.MD5` by default (rename it in **File > Project Settings > DDP and PQ sheet**). The image starts at 00:00:00 and uses 16-bit little-endian stereo PCM in 2352-byte sectors. A multi-CD project writes one folder per CD, each with its own PQ sheet and ZIP.

## PQ sheet

A printable A4 PDF for the plant, listing every track and index with times, ISRCs and the UPC/EAN, plus the project's PQ sheet notes and a "prepared by" line and logo from **Wyvern DDP > Settings > DDP and PQ sheet** (logo height in millimetres). **File > Export PQ Sheet** saves one on its own.

The file name comes from **File > Project Settings > DDP and PQ sheet > PQ sheet file name** (default "{folder} PQ sheet"). `{folder}` is the DDP folder's name; `{album}` and `{project}` also work. Characters a file name cannot hold become dashes.

## Verify an image

**File > Verify DDP Image** checks any DDP folder, not only ones you wrote. The report covers the DDP version and media type, `IMAGE.DAT` length against the map in `DDPMS`, UPC/EAN and ISRC codes, PQ timing rules, CD-Text pack checksums and every MD5 checksum, and lists the tracks as read back (start, pause, indexes, ISRC, title, performer). With no errors it reads "The image is valid and every checksum matches". **Show in Finder** opens the folder. For error messages, see [Verification messages](./troubleshooting#verification-messages).

<Shot name="ddp-report" only="dark" alt="The report after writing: every check passed and the image read back" />
