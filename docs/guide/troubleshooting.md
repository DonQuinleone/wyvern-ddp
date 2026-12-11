# Troubleshooting validation messages

Messages appear in the status bar list, beside their track and in the **Write DDP Image** dialog. Messages are errors, which stop the write, unless marked warning or note. In a multi-CD project each starts with "CD n:". Times are CD times.

## Tracks, indexes and length

| Message | Fix |
| --- | --- |
| The disc has no tracks | Add audio or a track marker. |
| n tracks, at most 99 are allowed | Remove tracks or move some to a second CD. |
| Track 1 starts at ..., it must start at 00:02:00 or later | Move track 1 later, or give it a pause of at least 2 seconds. |
| Track n: pregap starts after index 01 | Move the pause marker before the track start. |
| Track n starts before the previous track | Move the track later. |
| Track n: index nn is not after index nn; more than 99 indexes; an index lies beyond the end of the track | Put the indexes in order and inside the track, and delete extras. |
| Track n is ... long, the minimum is 4 seconds | Lengthen the track, or merge it with a neighbour. |
| The disc is ..., longer than the subcode can express | Shorten it below 99:59:74. |
| The disc is ..., longer than 79:57:74 needs overlength media (warning) | Shorten it, or confirm with the plant. |
| The disc is ..., longer than the configured maximum of ... (warning) | Shorten it, or raise the maximum in **File > Project Settings > Disc**. |

## ISRC and UPC/EAN

| Message | Fix |
| --- | --- |
| Track n: ISRC must have 12 characters, got n; must start with a two-letter country code; registrant code (characters 3 to 5) must be letters or digits; year and designation (characters 6 to 12) must be digits | Correct the ISRC. |
| Tracks n and m share ISRC ... (warning) | Give each its own, unless intended. |
| UPC/EAN may only contain digits; must have 12 (UPC-A) or 13 (EAN-13) digits, got n | Remove letters and punctuation (spaces and dashes are allowed), and enter the full code. |
| UPC/EAN check digit should be n | Use the digit the message gives. |

## CD-Text

| Message | Fix |
| --- | --- |
| ... "x" cannot be written as ISO 8859-1 CD-Text | Remove the character, or switch the CD to MS-JIS. |
| ... "x" cannot be written as MS-JIS CD-Text | Remove it. Half-width katakana is not allowed. |
| CD-Text could not be built | Shorten the text. The block has a fixed size, and MS-JIS holds about half as much. |
| CD-Text track count differs from the disc | Add or remove tracks to match, or edit any CD-Text field to rebuild it. |
| CD-Text has no album title, or no title for track n (warning) | Enter the missing titles. |

## Audio

| Message | Fix |
| --- | --- |
| Track 1 has ... of hidden audio before its index 01 (note) | None: the intended hidden track. |
| There is audio from ... before track 1 starts, which players skip (warning) | Move track 1 to the start of the audio, or turn on hidden audio. |
| "Hidden audio before track 1" is on, but there is no audio before index 01 (warning) | Turn it off, or place audio there. |
| Audio starts at ..., inside the first two seconds of the disc (warning) | Move the audio later. |
| Audio continues after the CD end marker and will be cut (warning) | Move the end marker, or trim the clip. |
| Some clips or lanes are muted and will be silent (warning) | Unmute or delete them. |
| Audio file missing: path | Restore the file, or right-click the clip and choose **Replace audio file**. |

## Verification messages

**File > Verify DDP Image** applies the same rules plus file checks. Errors mean the image on disk is wrong: write it again before sending it anywhere.

| Message | Fix |
| --- | --- |
| MD5 name does not match | The file changed after the checksum was written. Write the image again. |
| name is missing | Restore the file listed in the checksum file. |
| DDPID: unknown version | Not a DDP 2.00 image. |
| PQ descriptor has no lead-out (AA) entry | The PQ file is incomplete. Write the image again. |
| CD-Text pack CRC errors | `CDTEXT.BIN` is damaged. Write the image again. |
