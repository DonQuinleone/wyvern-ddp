# Multi-CD projects

One project can hold several CDs on one timeline, each written as its own DDP image.

- **Start a CD:** right-click a track and choose **Start a new CD here**. The new CD starts with a copy of CD 1's details, which you then edit separately: CD-Text, UPC/EAN, language, character set and hidden audio setting.
- **Join:** **Join with the previous CD** or **Join with the next CD** merges CDs. A CD's first track cannot be deleted, so join first.
- The new CD begins at the track's index 00, which must be at least 2 seconds before index 01. If not, the track and everything after it move later.
- Track numbers and times count from 1 and 00:00:00 on each CD, and the status bar and table prefix the CD number.
- Validation runs per CD; messages start with "CD n:".
- **File > Write DDP Image** writes one CD or all, in folders named "name CD1", "name CD2" and so on.
- PQ sheet and cue sheet exports ask which CD. **Export Tracks** numbers from 1 on each CD, so add `{disc}` to the file name template to keep names apart.
