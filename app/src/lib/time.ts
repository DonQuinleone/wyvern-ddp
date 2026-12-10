export const RATE = 44100;
export const FPS = 75;
export const SPF = 588;

const pad = (n: number) => String(n).padStart(2, "0");

/** CD time mm:ss:ff for a frame count. */
export function msf(frames: number): string {
  const neg = frames < 0;
  const f = Math.abs(Math.round(frames));
  const m = Math.floor(f / 4500);
  const s = Math.floor(f / 75) % 60;
  return `${neg ? "-" : ""}${pad(m)}:${pad(s)}:${pad(f % 75)}`;
}

/** Parses mm:ss:ff, ss:ff or a bare frame count; null when malformed. */
export function parseMsf(text: string): number | null {
  const t = text.trim();
  if (!t) return null;
  const parts = t.split(/[:.]/).map((p) => p.trim());
  if (parts.some((p) => !/^\d+$/.test(p))) return null;
  const n = parts.map(Number);
  if (n.length === 1) return n[0];
  if (n.length === 2) return n[0] * 75 + n[1];
  if (n.length === 3 && n[1] < 60 && n[2] < 75) return n[0] * 4500 + n[1] * 75 + n[2];
  return null;
}

/** Clock time h:mm:ss.mmm for a sample position. */
export function clock(samples: number): string {
  const ms = Math.floor((samples / RATE) * 1000);
  const h = Math.floor(ms / 3600000);
  const m = Math.floor(ms / 60000) % 60;
  const s = Math.floor(ms / 1000) % 60;
  return `${h}:${pad(m)}:${pad(s)}.${String(ms % 1000).padStart(3, "0")}`;
}

export const framesToSamples = (f: number) => f * SPF;
export const samplesToFrames = (s: number) => Math.floor(s / SPF);
export const roundToFrame = (s: number) => Math.round(s / SPF) * SPF;

export function db(gain: number): number {
  return gain > 0 ? 20 * Math.log10(gain) : -Infinity;
}

export function fmtDb(v: number, digits = 1): string {
  if (!isFinite(v) || v < -150) return "-inf";
  return v.toFixed(digits);
}
