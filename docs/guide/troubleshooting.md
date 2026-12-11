# Troubleshooting validation messages

Messages appear in the status bar list, beside the track they concern, and in the Write DDP Image dialog. Errors stop the write. Warnings and notes do not. In a multi-CD project each message starts with "CD n:".

| Message | Level | What to do |
| --- | --- | --- |
| The disc has no tracks | Error | Add audio or place a track marker. |
| n tracks, at most 99 are allowed | Error | Remove tracks or move some to a second CD. |
| Track 1 starts at ..., it must start at 00:02:00 or later | Error | Move track 1 later, or set its pause to at least 2 seconds. |
| Track n: pregap starts after index 01 | Error | Move the pause marker before the track start. |
| Track n starts before the previous track | Error | Move the track later, or shorten the previous track's indexes. |
| Track n: index nn is not after index nn | Error | Move the index so the indexes are in order. |
| Track n: more than 99 indexes | Error | Delete indexes. |
| Track n: an index lies beyond the end of the track | Error | Move the index inside the track, or delete it. |
| Track n is ... long, the minimum is 4 seconds | Error | Lengthen the track, or merge it with a neighbour. |
| Track n: ISRC must have 12 characters, got n | Error | Correct the ISRC. |
| Track n: ISRC must start with a two-letter country code | Error | Start the ISRC with letters. |
| Track n: ISRC registrant code (characters 3 to 5) must be letters or digits | Error | Correct the registrant code. |
| Track n: ISRC year and designation (characters 6 to 12) must be digits | Error | Use digits only in the last seven characters. |
| Tracks n and m share ISRC ... | Warning | Give each track its own ISRC, unless you intend the duplicate. |
| The disc is ..., longer than the subcode can express | Error | Shorten the disc below 99:59:74. |
| The disc is ..., longer than 79:57:74 needs overlength media | Warning | Shorten the disc, or confirm with the plant that overlength media is acceptable. |
| The disc is ..., longer than the configured maximum of ... | Warning | Shorten the disc, or raise the maximum in Project Settings, Disc. |
| UPC/EAN may only contain digits | Error | Remove letters and punctuation. Spaces and dashes are allowed. |
| UPC/EAN must have 12 (UPC-A) or 13 (EAN-13) digits, got n | Error | Enter the full code. |
| UPC/EAN check digit should be n | Error | Correct the code. The message gives the right check digit. |
| Album or track field: "x" cannot be written as ISO 8859-1 CD-Text | Error | Remove the character, or switch the CD's character set to MS-JIS. |
| Album or track field: "x" cannot be written as MS-JIS CD-Text | Error | Remove the character. Half-width katakana cannot be used. |
| CD-Text could not be built (message from the encoder) | Error | Shorten the text. The CD-Text block has a fixed size, and MS-JIS holds about half as much. |
| CD-Text track count differs from the disc | Error | Add or remove tracks to match, then retry. If it persists, edit any CD-Text field to rebuild it. |
| CD-Text has no album title | Warning | Enter an album title in the CD row of the table. |
| CD-Text has no title for track n | Warning | Enter the missing titles. |
| Track 1 has ... of hidden audio before its index 01 | Note | None. This is the intended hidden track. |
| There is audio from ... before track 1 starts, which players skip | Warning | Move track 1 to the start of the audio, or turn on Hidden audio before track 1. |
| "Hidden audio before track 1" is on, but there is no audio before index 01 | Warning | Turn the option off, or place audio before index 01. |
| Audio starts at ..., inside the first two seconds of the disc | Warning | Move the audio later so the first two seconds are silent. |
| Audio continues after the CD end marker and will be cut | Warning | Move the end marker after the last audio, or trim the clip. |
| Some clips or lanes are muted and will be silent | Warning | Unmute them, or delete them if you do not need them. |
| Audio file missing: path | Error | Restore the file, or right-click the clip and choose Replace audio file. |

Times in messages are CD times, minutes:seconds:frames.

## Verification messages

The report from File, Verify DDP Image uses the same timing and code rules, plus checks of the files themselves. Errors there mean the image on disk is wrong. Common ones:

| Message | What to do |
| --- | --- |
| MD5 name does not match | The file changed after the checksum was written. Write the image again. |
| name is missing | A file listed in the checksum file is not in the folder. Restore it. |
| DDPID: unknown version | The folder is not a DDP 2.00 image Wyvern DDP can read. |
| PQ descriptor has no lead-out (AA) entry | The PQ file is incomplete. Write the image again. |
| CD-Text pack CRC errors | `CDTEXT.BIN` is damaged. Write the image again. |

If a written image fails verification, write it again before sending it anywhere.
