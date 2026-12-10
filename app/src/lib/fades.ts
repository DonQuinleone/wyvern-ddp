// Mirrors crates/wyvern-core/src/fade.rs and FadeCurve::gain so what is drawn is what is heard.
import type { Clip, Fade, FadeCurve, Project } from "./types";

export const MIN_GAP = 1e-4;

export const PRESETS: { curve: FadeCurve; label: string }[] = [
  { curve: "linear", label: "Linear" },
  { curve: "equal-power", label: "Equal power" },
  { curve: "s-curve", label: "S-curve" },
  { curve: "cosine", label: "Cosine" },
  { curve: "exponential", label: "Exponential" },
  { curve: "exponential-steep", label: "Exponential, steep" },
  { curve: "logarithmic", label: "Logarithmic" },
  { curve: "logarithmic-steep", label: "Logarithmic, steep" },
];

export function curveLabel(c: FadeCurve): string {
  return c === "custom" ? "Custom" : (PRESETS.find((p) => p.curve === c)?.label ?? c);
}

/** Gain for position t in 0..1 of a fade-in; a custom curve on its own is linear. */
export function presetGain(curve: FadeCurve, t: number): number {
  t = Math.min(1, Math.max(0, t));
  switch (curve) {
    case "linear":
    case "custom":
      return t;
    case "equal-power":
      return Math.sin(t * (Math.PI / 2));
    case "exponential":
      return t * t;
    case "logarithmic":
      return 1 - (1 - t) * (1 - t);
    case "s-curve":
      return (1 - Math.cos(t * Math.PI)) / 2;
    case "cosine":
      return 1 - Math.cos(t * (Math.PI / 2));
    case "exponential-steep":
      return t * t * t;
    case "logarithmic-steep":
      return 1 - (1 - t) ** 3;
  }
}

/** A custom curve's knots: inner points sorted and clamped, framed by (0, 0) and (1, 1). */
export function knots(points: [number, number][] = []): [number[], number[]] {
  const inner = points
    .filter(([x, y]) => Number.isFinite(x) && Number.isFinite(y))
    .map(([x, y]): [number, number] => [x, Math.min(1, Math.max(0, y))])
    .filter(([x]) => x >= MIN_GAP && x <= 1 - MIN_GAP)
    .sort((a, b) => a[0] - b[0]);
  const xs = [0];
  const ys = [0];
  for (const [x, y] of inner) {
    if (x - xs[xs.length - 1] >= MIN_GAP) {
      xs.push(x);
      ys.push(y);
    }
  }
  xs.push(1);
  ys.push(1);
  return [xs, ys];
}

function endTangent(h0: number, h1: number, d0: number, d1: number): number {
  const m = ((2 * h0 + h1) * d0 - h0 * d1) / (h0 + h1);
  if (m * d0 <= 0) return 0;
  if (d0 * d1 <= 0 && Math.abs(m) > 3 * Math.abs(d0)) return 3 * d0;
  return m;
}

function tangents(xs: number[], ys: number[]): number[] {
  const n = xs.length;
  const h = xs.slice(1).map((x, k) => x - xs[k]);
  const d = h.map((hk, k) => (ys[k + 1] - ys[k]) / hk);
  if (n === 2) return [d[0], d[0]];
  const m = new Array<number>(n).fill(0);
  for (let k = 1; k < n - 1; k++) {
    if (d[k - 1] * d[k] > 0) {
      const w1 = 2 * h[k] + h[k - 1];
      const w2 = h[k] + 2 * h[k - 1];
      m[k] = (w1 + w2) / (w1 / d[k - 1] + w2 / d[k]);
    }
  }
  m[0] = endTangent(h[0], h[1], d[0], d[1]);
  m[n - 1] = endTangent(h[n - 2], h[n - 3], d[n - 2], d[n - 3]);
  return m;
}

export type Shape = (t: number) => number;

/** The fade's gain as a function of position in 0..1 from the silent end. */
export function fadeShape(f: Fade): Shape {
  if (f.curve !== "custom") return (t) => presetGain(f.curve, t);
  const [xs, ys] = knots(f.points);
  const ds = tangents(xs, ys);
  const n = xs.length;
  return (t) => {
    t = Math.min(1, Math.max(0, t));
    let k = 0;
    while (k < n - 2 && xs[k + 1] <= t) k++;
    const h = xs[k + 1] - xs[k];
    const s = (t - xs[k]) / h;
    const s2 = s * s;
    const s3 = s2 * s;
    const y =
      (2 * s3 - 3 * s2 + 1) * ys[k] + (s3 - 2 * s2 + s) * h * ds[k] + (3 * s2 - 2 * s3) * ys[k + 1] + (s3 - s2) * h * ds[k + 1];
    return Math.min(1, Math.max(0, y));
  };
}

/** Custom points that follow a preset closely, as a starting point for drawing. */
export function seedPoints(curve: FadeCurve): [number, number][] {
  return [0.25, 0.5, 0.75].map((t) => [t, presetGain(curve, t)]);
}

/** SVG path of a fade in a w by h box, drawn the way it sounds: rising for a fade-in, falling for a fade-out. */
export function curvePath(f: Fade, w: number, h: number, out = false, pad = 1.5): string {
  const shape = fadeShape(f);
  const n = 32;
  let d = "";
  for (let k = 0; k <= n; k++) {
    const u = k / n;
    const g = shape(out ? 1 - u : u);
    d += `${k ? "L" : "M"}${(pad + u * (w - 2 * pad)).toFixed(2)} ${(pad + (1 - g) * (h - 2 * pad)).toFixed(2)}`;
  }
  return d;
}

const end = (c: Clip) => c.position + c.length;

/**
 * The clips either side of a fade: a fade-in is paired with the clip it overlaps or butts
 * against earlier on the lane, a fade-out with the one after it, making a crossfade.
 */
export function fadePair(p: Project, clipId: number, side: "in" | "out"): { out: number | null; in: number | null } {
  const c = p.clips.find((k) => k.id === clipId);
  if (!c) return { out: null, in: null };
  const lane = p.clips.filter((k) => k.lane === c.lane && k.id !== c.id);
  if (side === "in") {
    const before = lane.filter((a) => a.position < c.position && end(a) >= c.position && end(a) < end(c));
    const a = before.sort((x, y) => end(y) - end(x))[0];
    return { out: a?.id ?? null, in: c.id };
  }
  const after = lane.filter((b) => b.position > c.position && b.position <= end(c) && end(b) > end(c));
  const b = after.sort((x, y) => x.position - y.position)[0];
  return { out: c.id, in: b?.id ?? null };
}
