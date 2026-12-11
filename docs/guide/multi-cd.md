# Multi-CD projects

One project can hold several CDs on one timeline. Each is written as its own DDP image.

- Right-click a track and choose Start a new CD here. That track becomes track 1 of a new CD. The new CD starts with a copy of CD 1's details, and you can edit them separately.
- The new CD begins at the track's index 00. That must lie at least 2 seconds before index 01. If it does not, the track and everything after it move later.
- Track numbers and times count from 1 and from 00:00:00 on each CD. The status bar and table prefix them with the CD number.
- Each CD has its own CD-Text, UPC/EAN, language and character set, and its own hidden audio setting.
- Join with the previous CD or Join with the next CD merges CDs again.
- The track that starts a CD cannot be deleted. Join the CD with the previous one first.
- Validation runs on each CD, and each message starts with "CD n:".
- File, Write DDP Image can write one CD or all of them. Folders are named "name CD1", "name CD2" and so on.
- PQ sheets and cue sheet exports ask which CD. Export Tracks numbers tracks from 1 on each CD, so add `{disc}` to the file name template to keep names apart.
