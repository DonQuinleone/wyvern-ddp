# Writing and verifying a DDP image

## Before you write

The status bar must show no errors. Warnings do not block the write, but read them. The Write DDP Image dialog lists errors and warnings again and keeps the button disabled while an error remains.

## Writing

Choose File, Write DDP Image (Cmd Shift D), or press Write DDP on the toolbar.

1. Set the folder name. The default is the album title with "DDP" after it.
2. Choose where to save it.
3. Choose which options to use.
4. Press Write DDP image.

If the folder already holds files, Wyvern DDP asks before replacing them.

The folder holds `DDPID`, `DDPMS`, `PQDESCR`, `IMAGE.DAT`, `CDTEXT.BIN` (when CD-Text is present) and a checksum file. The default checksum file is `CHECKSUM.MD5`. Change its name in File, Project Settings, DDP and PQ sheet. The image starts at 00:00:00 and uses 16-bit little-endian stereo PCM in 2352-byte sectors.

The options are:

| Option | Effect |
| --- | --- |
| Save a PQ sheet PDF beside it | Writes "name PQ sheet.pdf" next to the folder |
| Pack it into a ZIP file for upload | Writes "name.zip" next to the folder |
| Read it back and verify the checksums | Opens a report after writing |

If Settings, DDP and PQ sheet, "Start playback from the start of the disc when the image is written" is on, playback starts from the start of the first CD written once the image is on disk.

A multi-CD project writes one folder per CD, each with its own PQ sheet and ZIP if you chose them.

## PQ sheet

The PQ sheet is a printable A4 PDF for the plant. It lists every track and index with times, ISRCs and the UPC/EAN. It carries the notes from Project Settings and a "prepared by" line and logo from Settings, DDP and PQ sheet (the logo height is in millimetres). You can also save one on its own with File, Export PQ Sheet. The file name comes from File, Project Settings, DDP and PQ sheet, PQ sheet file name. The default is "{folder} PQ sheet". {folder} is the name of the DDP folder, and {album} and {project} also work. Characters that file names cannot hold become dashes.

## Verifying

File, Verify DDP Image checks any DDP folder, not only ones you wrote. The report lists:

- the DDP version and media type
- the length of `IMAGE.DAT` against the map in `DDPMS`
- the UPC/EAN and ISRC codes
- the PQ timing rules
- the CD-Text pack checksums
- every MD5 checksum

It also shows the tracks as read back from the image, with start, pause, indexes, ISRC, title and performer. The verdict reads "The image is valid and every checksum matches" when there are no errors. Show in Finder opens the folder.
