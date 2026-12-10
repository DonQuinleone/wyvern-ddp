import type { Project } from "./types";

/** Track 1 starts at 00:02:00 at the earliest. */
const FIRST_START = 150;

/** Adds a track marker at a frame and returns the new track's index, or -1 when a marker is already there. */
export function addTrack(p: Project, frame: number): number {
  if (p.tracks.some((t) => t.start === frame || t.pregap === frame)) return -1;
  const id = p.next_id++;
  const old = p.tracks[0];
  const first = !old || frame < old.start;
  const start = first ? Math.max(FIRST_START, frame) : frame;
  if (first && old) {
    // The old track 1 becomes track 2 and gets the default pause instead of its pause from 00:00:00.
    const pause = p.settings.pause_frames;
    old.pregap = pause > 0 ? Math.max(start + 1, old.start - pause) : null;
    if (old.pregap === old.start) old.pregap = null;
  }
  p.tracks.push({
    id,
    pregap: first ? 0 : null,
    start,
    indexes: [],
    text: { title: "", performer: "", songwriter: "", composer: "", arranger: "", message: "" },
    isrc: "",
    copy_permitted: false,
    pre_emphasis: false,
  });
  p.tracks.sort((a, b) => a.start - b.start);
  // Subindexes past the new track's start now belong to it.
  for (let i = 0; i + 1 < p.tracks.length; i++) {
    const nextStart = p.tracks[i + 1].pregap ?? p.tracks[i + 1].start;
    const moved = p.tracks[i].indexes.filter((ix) => ix >= nextStart);
    p.tracks[i].indexes = p.tracks[i].indexes.filter((ix) => ix < nextStart);
    p.tracks[i + 1].indexes = [...moved.filter((ix) => ix > p.tracks[i + 1].start), ...p.tracks[i + 1].indexes].sort((a, b) => a - b);
  }
  if (p.end <= start) p.end = start + 300;
  return p.tracks.findIndex((t) => t.id === id);
}

/** Whether track i starts a CD; the first track of a CD cannot be deleted. */
export const startsDisc = (p: Project, i: number) => i === 0 || !!p.tracks[i]?.new_disc;

/** Deletes track markers, folding each into the track before it as an index. CDs' first tracks stay. */
export function deleteTracks(p: Project, rows: number[]) {
  for (const r of [...rows].sort((a, b) => b - a)) {
    if (startsDisc(p, r)) continue;
    const [gone] = p.tracks.splice(r, 1);
    p.tracks[r - 1].indexes.push(gone.start, ...gone.indexes);
  }
}
