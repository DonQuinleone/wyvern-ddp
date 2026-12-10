<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { api } from "../lib/api";
  import { app } from "../lib/store.svelte";
  import { RATE, SPF, db, fmtDb } from "../lib/time";
  import { MIN_GAP, PRESETS, curveLabel, fadePair, fadeShape, seedPoints, type Shape } from "../lib/fades";
  import type { Clip, Fade, FadeCurve, Project } from "../lib/types";
  import Dialog from "./Dialog.svelte";
  import CurveIcon from "./CurveIcon.svelte";
  import Icon from "./Icon.svelte";

  type Side = "out" | "in";
  type Solo = "both" | Side;

  const RULER = 28;
  const HEIGHT = 300;
  const PAD = 10;

  const doc = app.doc!;
  const target = app.fades!;
  const ids = fadePair(doc.project, target.clip, target.side);
  const cross = ids.out != null && ids.in != null;
  const sides: Side[] = (["out", "in"] as Side[]).filter((s) => ids[s] != null);
  // The y axis leaves room above unity so the sum of a crossfade can be seen bulging past 0 dB.
  const GMAX = cross ? 1.5 : 1.08;

  const startJson = JSON.stringify(doc.snapshot);
  const startDepth = doc.undoStack.length;

  const outClip = $derived(ids.out == null ? undefined : doc.project.clips.find((c) => c.id === ids.out));
  const inClip = $derived(ids.in == null ? undefined : doc.project.clips.find((c) => c.id === ids.in));

  let active = $state<Side>(target.side);
  let draw = $state(false);
  let link = $state(false);
  let sum = $state<"power" | "amplitude">("power");
  let solo = $state<Solo>("both");
  let bypass = $state(false);
  let loop = $state(false);
  let auditioning = $state(false);
  let startedAt = 0;

  let host: HTMLDivElement;
  let canvas: HTMLCanvasElement;
  let width = $state(900);
  let view = $state({ start: 0, spp: 4 });
  let hoverS = $state<number | null>(null);
  let cursor = $state("default");
  let waveVersion = $state(0);
  let hoverPoint = $state<number | null>(null);
  let ready = false;

  if (cross) {
    const a = doc.project.clips.find((c) => c.id === ids.out)!;
    const b = doc.project.clips.find((c) => c.id === ids.in)!;
    link = a.fade_out.length === b.fade_in.length && a.fade_out.curve === b.fade_in.curve && JSON.stringify(a.fade_out.points ?? []) === JSON.stringify(b.fade_in.points ?? []);
  }

  const clipOf = (side: Side) => (side === "out" ? outClip : inClip);
  const fadeOf = (side: Side): Fade | undefined => (side === "out" ? outClip?.fade_out : inClip?.fade_in);
  const end = (c: Clip) => c.position + c.length;
  const other = (s: Side): Side => (s === "out" ? "in" : "out");

  /** Timeline span of a side's fade. */
  function span(side: Side): [number, number] | null {
    const c = clipOf(side);
    if (!c) return null;
    return side === "out" ? [end(c) - c.fade_out.length, end(c)] : [c.position, c.position + c.fade_in.length];
  }

  const shapes = $derived({
    out: outClip ? fadeShape(outClip.fade_out) : null,
    in: inClip ? fadeShape(inClip.fade_in) : null,
  });

  /** The region the editor is about: both fades, the overlap between the clips, and its centre. */
  const region = $derived.by(() => {
    const spans = sides.map(span).filter((s): s is [number, number] => !!s);
    let a = Math.min(...spans.map((s) => s[0]));
    let b = Math.max(...spans.map((s) => s[1]));
    // Times read from the edit point: the middle of a crossfade, or the clip edge a lone fade sits on.
    let centre = inClip ? inClip.position : outClip ? end(outClip) : 0;
    if (outClip && inClip) {
      a = Math.min(a, inClip.position);
      b = Math.max(b, end(outClip));
      centre = (inClip.position + end(outClip)) / 2;
    }
    if (!Number.isFinite(a)) a = b = centre = 0;
    return { a, b, centre };
  });
  const startCentre = untrack(() => region.centre);

  /** A side's fade gain at a timeline sample, as the curves show it. */
  function sideGain(side: Side, s: number): number {
    const sp = span(side);
    const shape = shapes[side];
    if (!sp || !shape) return 0;
    const [a, b] = sp;
    const len = b - a;
    if (side === "out") {
      if (s >= b) return 0;
      if (s < a || len <= 0) return 1;
      return shape((b - s) / len);
    }
    if (s < a) return 0;
    if (s >= b || len <= 0) return 1;
    return shape((s - a) / len);
  }

  function sumGain(s: number): number {
    const g = sides.map((side) => sideGain(side, s));
    return sum === "power" ? Math.sqrt(g.reduce((t, v) => t + v * v, 0)) : g.reduce((t, v) => t + v, 0);
  }

  // Geometry.
  const xOf = (s: number) => (s - view.start) / view.spp;
  const sOf = (x: number) => view.start + x * view.spp;
  const yOf = (g: number) => RULER + PAD + (1 - g / GMAX) * (HEIGHT - RULER - 2 * PAD);
  const gOf = (y: number) => (1 - (y - RULER - PAD) / (HEIGHT - RULER - 2 * PAD)) * GMAX;

  function lane(side: Side): { y: number; h: number } {
    const h = HEIGHT - RULER;
    if (!cross) return { y: RULER, h };
    return side === "out" ? { y: RULER, h: h / 2 } : { y: RULER + h / 2, h: h / 2 };
  }

  function fit() {
    const { a, b } = region;
    const w = b > a ? Math.max(b - a, RATE * 0.02) : RATE * 2;
    view.spp = Math.max(0.05, (w * 1.7) / Math.max(200, width));
    view.start = (a + b) / 2 - (width / 2) * view.spp;
  }

  function zoom(f: number, anchor = width / 2) {
    const at = sOf(anchor);
    view.spp = Math.min((120 * RATE) / Math.max(200, width), Math.max(0.05, view.spp * f));
    view.start = at - anchor * view.spp;
  }

  // Waveforms, fetched for exactly what is on screen.
  type Wave = { src0: number; len: number; buckets: number; data: Float32Array };
  const waves: Record<Side, Wave | null> = { out: null, in: null };
  const tokens: Record<Side, number> = { out: 0, in: 0 };
  let waveTimer: ReturnType<typeof setTimeout> | undefined;

  function fetchWaves() {
    for (const side of sides) {
      const c = clipOf(side);
      const src = c && doc.project.sources.find((s) => s.id === c.source);
      if (!c || !src) continue;
      const v0 = sOf(0);
      const v1 = sOf(width);
      const p0 = Math.max(0, Math.floor(c.offset + (v0 - c.position)));
      const p1 = Math.min(src.length, Math.ceil(c.offset + (v1 - c.position)));
      if (p1 <= p0) continue;
      const buckets = Math.max(1, Math.min(p1 - p0, Math.ceil((p1 - p0) / view.spp)));
      const w = waves[side];
      if (w && w.src0 === p0 && w.len === p1 - p0 && w.buckets === buckets) continue;
      const token = ++tokens[side];
      api
        .waveDetail($state.snapshot(src), p0, p1 - p0, buckets)
        .then((buf) => {
          if (token !== tokens[side]) return;
          waves[side] = { src0: p0, len: p1 - p0, buckets, data: new Float32Array(buf) };
          waveVersion++;
        })
        .catch((e) => app.notify("error", `Waveform: ${e}`));
    }
  }

  $effect(() => {
    void view.start;
    void view.spp;
    void width;
    void outClip?.offset;
    void outClip?.position;
    void inClip?.offset;
    void inClip?.position;
    clearTimeout(waveTimer);
    waveTimer = setTimeout(fetchWaves, 40);
  });

  /** Min and max of a clip's source over [p0, p1), from whatever detail has arrived. */
  function peak(w: Wave, p0: number, p1: number): [number, number] | null {
    const b0 = Math.floor(((p0 - w.src0) / w.len) * w.buckets);
    const b1 = Math.max(b0 + 1, Math.floor(((p1 - w.src0) / w.len) * w.buckets));
    if (b1 <= 0 || b0 >= w.buckets) return null;
    let lo = Infinity;
    let hi = -Infinity;
    for (let b = Math.max(0, b0); b < Math.min(w.buckets, b1); b++) {
      lo = Math.min(lo, w.data[b * 4], w.data[b * 4 + 2]);
      hi = Math.max(hi, w.data[b * 4 + 1], w.data[b * 4 + 3]);
    }
    return [lo, hi];
  }

  function envelope(c: Clip, s: number, fi: Shape, fo: Shape): number {
    const rel = s - c.position;
    let g = 10 ** (c.gain_db / 20);
    if (c.fade_in.length > 0 && rel < c.fade_in.length) g *= fi(rel / c.fade_in.length);
    const fromEnd = c.length - rel;
    if (c.fade_out.length > 0 && fromEnd < c.fade_out.length) g *= fo(fromEnd / c.fade_out.length);
    return g;
  }

  function cssVar(name: string) {
    return getComputedStyle(host).getPropertyValue(name).trim();
  }

  function draw_() {
    if (!canvas) return;
    const dpr = window.devicePixelRatio || 1;
    if (canvas.width !== width * dpr || canvas.height !== HEIGHT * dpr) {
      canvas.width = width * dpr;
      canvas.height = HEIGHT * dpr;
    }
    const g = canvas.getContext("2d")!;
    g.setTransform(dpr, 0, 0, dpr, 0, 0);
    const col = {
      panel: cssVar("--panel"),
      sunken: cssVar("--sunken"),
      line: cssVar("--line"),
      strong: cssVar("--line-strong"),
      text: cssVar("--text"),
      muted: cssVar("--muted"),
      faint: cssVar("--faint"),
      play: cssVar("--playhead"),
      out: cssVar("--fe-out"),
      in: cssVar("--fe-in"),
    };
    g.clearRect(0, 0, width, HEIGHT);
    g.fillStyle = col.sunken;
    g.fillRect(0, RULER, width, HEIGHT - RULER);

    // Waveforms: source material beyond the clip edges faintly, the clip itself as heard
    // through its fades over a ghost of the unfaded audio.
    for (const side of sides) {
      const c = clipOf(side)!;
      const { y, h } = lane(side);
      const mid = y + h / 2;
      const half = h / 2 - 4;
      const fi = fadeShape(c.fade_in);
      const fo = fadeShape(c.fade_out);
      const w = waves[side];
      const tint = side === "out" ? col.out : col.in;
      g.fillStyle = tint;
      g.globalAlpha = 0.05;
      const cx0 = Math.max(0, xOf(c.position));
      const cx1 = Math.min(width, xOf(end(c)));
      if (cx1 > cx0) g.fillRect(cx0, y, cx1 - cx0, h);
      g.globalAlpha = 1;
      if (cross && side === "out") {
        g.fillStyle = col.line;
        g.fillRect(0, y + h - 0.5, width, 1);
      }
      if (!w) continue;
      // Close in, each pixel holds at most a sample or so: join them as a line instead of bars.
      const line = view.spp < 1.5;
      const ghost = new Path2D();
      const heard = new Path2D();
      let joinGhost = false;
      let joinHeard = false;
      for (let x = 0; x < width; x++) {
        const s0 = sOf(x);
        const s1 = s0 + view.spp;
        const p = peak(w, c.offset + (s0 - c.position), c.offset + (s1 - c.position));
        const inside = s0 >= c.position && s0 < end(c);
        if (!p) {
          joinGhost = joinHeard = false;
          continue;
        }
        const env = inside ? envelope(c, s0, fi, fo) : 1;
        if (line) {
          const v = (p[0] + p[1]) / 2;
          const yOfV = (gain: number) => mid - Math.max(-1, Math.min(1, v * gain)) * half;
          if (joinGhost) ghost.lineTo(x, yOfV(1));
          else ghost.moveTo(x, yOfV(1));
          joinGhost = true;
          if (inside) {
            if (joinHeard) heard.lineTo(x, yOfV(env));
            else heard.moveTo(x, yOfV(env));
          }
          joinHeard = inside;
          continue;
        }
        const bar = (gain: number) => {
          const top = Math.max(-1, Math.min(1, p[1] * gain));
          const bot = Math.max(-1, Math.min(1, p[0] * gain));
          g.fillRect(x, mid - top * half, 1, Math.max(1, (top - bot) * half));
        };
        g.fillStyle = col.faint;
        g.globalAlpha = inside ? 0.4 : 0.3;
        bar(1);
        if (inside) {
          g.fillStyle = tint;
          g.globalAlpha = 0.85;
          bar(env);
        }
      }
      if (line) {
        g.lineWidth = 1;
        g.strokeStyle = col.faint;
        g.globalAlpha = 0.5;
        g.stroke(ghost);
        g.strokeStyle = tint;
        g.globalAlpha = 1;
        g.stroke(heard);
      }
      g.globalAlpha = 1;
    }

    // Gain grid, labelled in dB.
    g.font = "10px 'IBM Plex Mono'";
    g.textAlign = "right";
    for (const [gain, label] of [
      [1.413, "+3"],
      [1, "0 dB"],
      [0.708, "-3"],
      [0.5, "-6"],
      [0.25, "-12"],
      [0.1, "-20"],
    ] as const) {
      if (gain > GMAX) continue;
      const y = Math.round(yOf(gain)) + 0.5;
      g.strokeStyle = col.strong;
      g.globalAlpha = gain === 1 ? 0.9 : 0.45;
      g.setLineDash(gain === 1 ? [] : [2, 4]);
      g.beginPath();
      g.moveTo(0, y);
      g.lineTo(width, y);
      g.stroke();
      g.globalAlpha = 1;
      g.fillStyle = col.muted;
      g.fillText(label, width - 6, y - 3);
    }
    g.setLineDash([]);
    g.textAlign = "left";

    // Clip edges and fade boundaries.
    for (const side of sides) {
      const c = clipOf(side)!;
      const tint = side === "out" ? col.out : col.in;
      const edge = Math.round(xOf(side === "out" ? end(c) : c.position)) + 0.5;
      g.strokeStyle = tint;
      g.lineWidth = 1;
      g.beginPath();
      g.moveTo(edge, RULER);
      g.lineTo(edge, HEIGHT);
      g.stroke();
      const sp = span(side)!;
      const bx = Math.round(xOf(side === "out" ? sp[0] : sp[1])) + 0.5;
      g.setLineDash([3, 3]);
      g.globalAlpha = 0.7;
      g.beginPath();
      g.moveTo(bx, RULER);
      g.lineTo(bx, HEIGHT);
      g.stroke();
      g.setLineDash([]);
      g.globalAlpha = 1;
    }

    // Curves: the inactive side first so the one being edited sits on top.
    const order = sides.includes(active) ? [...sides.filter((s) => s !== active), active] : sides;
    for (const side of order) {
      g.strokeStyle = side === "out" ? col.out : col.in;
      g.lineWidth = side === active ? 2.25 : 1.25;
      g.globalAlpha = side === active ? 1 : 0.7;
      g.beginPath();
      for (let x = 0; x <= width; x += 1) {
        const y = yOf(sideGain(side, sOf(x)));
        if (x === 0) g.moveTo(x, y);
        else g.lineTo(x, y);
      }
      g.stroke();
    }
    g.globalAlpha = 1;
    if (cross) {
      g.strokeStyle = col.text;
      g.globalAlpha = 0.55;
      g.lineWidth = 1.25;
      g.setLineDash([5, 4]);
      g.beginPath();
      for (let x = 0; x <= width; x += 1) {
        const y = Math.max(RULER + 1, yOf(sumGain(sOf(x))));
        if (x === 0) g.moveTo(x, y);
        else g.lineTo(x, y);
      }
      g.stroke();
      g.setLineDash([]);
      g.globalAlpha = 1;
    }

    // Points of the side being edited; the fixed ends are hollow.
    const f = fadeOf(active);
    const sp = span(active);
    if (f && sp && sp[1] > sp[0]) {
      const tint = active === "out" ? col.out : col.in;
      for (const [x, y] of [pointXY(active, 0, 0), pointXY(active, 1, 1)]) {
        g.strokeStyle = tint;
        g.lineWidth = 1.5;
        g.strokeRect(x - 3, y - 3, 6, 6);
      }
      if (f.curve === "custom") {
        (f.points ?? []).forEach(([t, gv], i) => {
          const [x, y] = pointXY(active, t, gv);
          g.fillStyle = tint;
          g.beginPath();
          g.arc(x, y, hoverPoint === i ? 6 : 4.5, 0, Math.PI * 2);
          g.fill();
          g.strokeStyle = col.panel;
          g.lineWidth = 1.5;
          g.stroke();
        });
      }
    }

    // Ruler: time from the centre of the edit.
    g.fillStyle = col.panel;
    g.fillRect(0, 0, width, RULER);
    g.fillStyle = col.line;
    g.fillRect(0, RULER - 1, width, 1);
    const msPerPx = (view.spp / RATE) * 1000;
    const steps = [0.05, 0.1, 0.2, 0.5, 1, 2, 5, 10, 20, 50, 100, 200, 500, 1000, 2000, 5000, 10000, 20000];
    const step = steps.find((s) => s / msPerPx >= 64) ?? 20000;
    const stepS = (step / 1000) * RATE;
    const c0 = region.centre;
    const first = Math.ceil((sOf(0) - c0) / stepS);
    g.font = "10px 'IBM Plex Mono'";
    for (let k = first; c0 + k * stepS < sOf(width); k++) {
      const x = Math.round(xOf(c0 + k * stepS)) + 0.5;
      g.fillStyle = col.strong;
      g.fillRect(x, RULER - 7, 1, 7);
      if (cross && k === 0) continue;
      g.fillStyle = col.muted;
      g.fillText(fmtOffset(k * step), x + 3, 11);
    }
    for (const side of sides) {
      const sp = span(side)!;
      handle(g, xOf(side === "out" ? sp[0] : sp[1]), side === "out" ? col.out : col.in, side === "out" ? 1 : -1);
    }
    if (cross) {
      const x = xOf(c0);
      g.fillStyle = col.text;
      g.beginPath();
      g.moveTo(x, 1);
      g.lineTo(x + 6, 7);
      g.lineTo(x, 13);
      g.lineTo(x - 6, 7);
      g.fill();
    }

    // Pointer and playhead.
    if (hoverS != null) {
      const x = Math.round(xOf(hoverS)) + 0.5;
      g.strokeStyle = col.text;
      g.globalAlpha = 0.35;
      g.beginPath();
      g.moveTo(x, RULER);
      g.lineTo(x, HEIGHT);
      g.stroke();
      g.globalAlpha = 1;
    }
    if (auditioning) {
      const x = Math.round(xOf(doc.playhead)) + 0.5;
      g.fillStyle = col.play;
      g.fillRect(x - 0.75, 0, 1.5, HEIGHT);
    }
  }

  function handle(g: CanvasRenderingContext2D, x: number, color: string, dir: 1 | -1) {
    g.fillStyle = color;
    g.beginPath();
    g.moveTo(x, RULER - 1);
    g.lineTo(x, RULER - 13);
    g.lineTo(x + 7 * dir, RULER - 13);
    g.lineTo(x + 7 * dir, RULER - 6);
    g.closePath();
    g.fill();
  }

  function fmtOffset(ms: number): string {
    if (Math.abs(ms) < 1e-9) return "0";
    const sign = ms > 0 ? "+" : "-";
    const a = Math.abs(ms);
    if (a >= 1000) return `${sign}${Number((a / 1000).toFixed(2))} s`;
    return `${sign}${Number(a.toFixed(2))} ms`;
  }

  /** Canvas position of a stored point: time from the silent end, so a fade-out is mirrored. */
  function pointXY(side: Side, t: number, gv: number): [number, number] {
    const [a, b] = span(side)!;
    const u = side === "in" ? t : 1 - t;
    return [xOf(a + u * (b - a)), yOf(gv)];
  }

  /** The stored point under a canvas position, or null outside the fade unless clamped to it. */
  function pointAt(side: Side, x: number, y: number, clamp = false): [number, number] | null {
    const sp = span(side);
    if (!sp || sp[1] <= sp[0]) return null;
    let u = (sOf(x) - sp[0]) / (sp[1] - sp[0]);
    if (clamp) u = Math.min(1 - MIN_GAP, Math.max(MIN_GAP, u));
    if (u <= 0 || u >= 1) return null;
    const t = side === "in" ? u : 1 - u;
    return [t, Math.min(1, Math.max(0, gOf(y)))];
  }

  let frame = 0;
  function schedule() {
    if (frame) return;
    frame = requestAnimationFrame(() => {
      frame = 0;
      draw_();
    });
  }

  $effect(() => {
    void JSON.stringify(outClip);
    void JSON.stringify(inClip);
    void view.start;
    void view.spp;
    void width;
    void hoverS;
    void hoverPoint;
    void active;
    void sum;
    void waveVersion;
    void (auditioning && doc.playhead);
    void app.theme;
    schedule();
  });

  // Editing. Each gesture is one undo step: the first change records the state before it.

  function live(p: Project, side: Side): { clip: Clip; fade: Fade } {
    const clip = p.clips.find((c) => c.id === ids[side])!;
    return { clip, fade: side === "out" ? clip.fade_out : clip.fade_in };
  }

  function maxLength(p: Project, side: Side): number {
    const c = live(p, side).clip;
    return side === "out" ? c.length - c.fade_in.length : c.length - c.fade_out.length;
  }

  function setLength(p: Project, side: Side, len: number) {
    live(p, side).fade.length = Math.max(0, Math.min(maxLength(p, side), Math.round(len)));
  }

  /** Copies a side's shape and length to the other side, making the crossfade symmetric. */
  function mirror(p: Project, from: Side) {
    if (!cross) return;
    const a = live(p, from).fade;
    const b = live(p, other(from)).fade;
    b.curve = a.curve;
    b.points = (a.points ?? []).map(([t, g]) => [t, g]);
    setLength(p, other(from), a.length);
  }

  function linked(p: Project, side: Side) {
    if (link) mirror(p, side);
  }

  function choosePreset(side: Side, curve: FadeCurve) {
    doc.edit(`${curveLabel(curve)} fade`, (p) => {
      live(p, side).fade.curve = curve;
      linked(p, side);
    });
    active = side;
  }

  function makeCustom(side: Side) {
    const f = fadeOf(side);
    if (!f) return;
    if (f.curve !== "custom")
      doc.edit("Custom fade", (p) => {
        // Points drawn earlier come back; otherwise drawing starts from the current shape.
        const lf = live(p, side).fade;
        if (!lf.points?.length) lf.points = seedPoints(lf.curve);
        lf.curve = "custom";
        linked(p, side);
      });
    active = side;
    draw = true;
  }

  function editLength(side: Side, len: number) {
    if (!Number.isFinite(len)) return;
    doc.edit("Fade length", (p) => {
      setLength(p, side, len);
      linked(p, side);
    });
  }

  function toggleLink() {
    link = !link;
    if (link && cross) doc.edit("Link fades", (p) => mirror(p, active));
  }

  const overlap = $derived(outClip && inClip ? Math.max(0, end(outClip) - inClip.position) : 0);

  /** Sets how far the clips overlap, about the crossfade's centre, using the audio beyond each clip's edge. */
  function setOverlap(o: number) {
    if (!cross || !Number.isFinite(o)) return;
    doc.edit("Crossfade length", (p) => {
      const a = live(p, "out").clip;
      const b = live(p, "in").clip;
      const sa = p.sources.find((s) => s.id === a.source)!;
      const centre = (end(a) + b.position) / 2;
      o = Math.max(0, Math.round(o));
      const newEnd = Math.max(a.position + a.fade_in.length + SPF, Math.min(a.position + sa.length - a.offset, end(b) - SPF, Math.round(centre + o / 2)));
      const newStart = Math.max(0, b.position - b.offset, a.position + SPF, Math.min(end(b) - b.fade_out.length - SPF, newEnd - o));
      a.length = newEnd - a.position;
      const d = newStart - b.position;
      b.position += d;
      b.offset += d;
      b.length -= d;
      const ov = Math.max(0, newEnd - newStart);
      setLength(p, "out", ov);
      setLength(p, "in", ov);
    });
  }

  /** Moves the crossfade along the timeline, trading audio between the clips while the music stays put. */
  function roll(p: Project, orig: Project, d: number) {
    const oa = orig.clips.find((c) => c.id === ids.out)!;
    const ob = orig.clips.find((c) => c.id === ids.in)!;
    const sa = orig.sources.find((s) => s.id === oa.source)!;
    const hi = Math.min(sa.length - (oa.offset + oa.length), ob.length - ob.fade_in.length - ob.fade_out.length - SPF);
    const lo = Math.max(-ob.offset, -ob.position, -(oa.length - oa.fade_in.length - oa.fade_out.length - SPF));
    d = Math.round(Math.max(Math.min(lo, 0), Math.min(Math.max(hi, 0), d)));
    const a = live(p, "out").clip;
    const b = live(p, "in").clip;
    a.length = oa.length + d;
    b.position = ob.position + d;
    b.offset = ob.offset + d;
    b.length = ob.length - d;
  }

  function nudge(frames: number) {
    if (!cross) return;
    const orig = doc.snapshot;
    doc.edit("Move crossfade", (p) => roll(p, orig, frames * SPF));
  }

  // Pointer interaction.

  type Drag =
    | { kind: "point"; index: number; started: boolean }
    | { kind: "length"; side: Side; s0: number; len0: number; started: boolean }
    | { kind: "centre"; s0: number; orig: Project; started: boolean }
    | { kind: "pan"; x0: number; start0: number };
  let drag: Drag | null = null;

  function local(e: MouseEvent) {
    const r = canvas.getBoundingClientRect();
    return { x: e.clientX - r.left, y: e.clientY - r.top };
  }

  function pointIndexAt(x: number, y: number): number | null {
    const f = fadeOf(active);
    if (!f || f.curve !== "custom" || !span(active) || span(active)![1] <= span(active)![0]) return null;
    let best: number | null = null;
    let bd = 8;
    (f.points ?? []).forEach(([t, g], i) => {
      const [px, py] = pointXY(active, t, g);
      const d = Math.hypot(px - x, py - y);
      if (d < bd) {
        bd = d;
        best = i;
      }
    });
    return best;
  }

  type RulerHit = { kind: "length"; side: Side } | { kind: "centre" } | null;
  function rulerHit(x: number, y: number): RulerHit {
    if (y > RULER + 2) return null;
    // The diamond sits in the upper half of the ruler and the length tabs in the lower, so all
    // stay reachable when they coincide.
    const centre = cross && Math.abs(x - xOf(region.centre)) <= 7;
    if (centre && y < 14) return { kind: "centre" };
    for (const side of sides) {
      const sp = span(side)!;
      const hx = xOf(side === "out" ? sp[0] : sp[1]);
      const dir = side === "out" ? 1 : -1;
      if (y >= 12 && (x - hx) * dir >= -3 && (x - hx) * dir <= 10) return { kind: "length", side };
    }
    return centre ? { kind: "centre" } : null;
  }

  function curveSideAt(x: number, y: number): Side | null {
    for (const side of sides) if (side !== active && Math.abs(yOf(sideGain(side, sOf(x))) - y) <= 6) return side;
    return null;
  }

  function removePoint(i: number) {
    doc.edit("Remove fade point", (p) => {
      const f = live(p, active).fade;
      f.points = (f.points ?? []).filter((_, k) => k !== i);
      linked(p, active);
    });
    hoverPoint = null;
  }

  function onDown(e: PointerEvent) {
    if (e.button !== 0) return;
    host.focus();
    const { x, y } = local(e);
    canvas.setPointerCapture(e.pointerId);
    const r = rulerHit(x, y);
    if (r?.kind === "centre") {
      drag = { kind: "centre", s0: sOf(x), orig: doc.snapshot, started: false };
      return;
    }
    if (r?.kind === "length") {
      active = r.side;
      drag = { kind: "length", side: r.side, s0: sOf(x), len0: fadeOf(r.side)!.length, started: false };
      return;
    }
    const pi = pointIndexAt(x, y);
    if (pi != null) {
      if (e.altKey) return removePoint(pi);
      drag = { kind: "point", index: pi, started: false };
      return;
    }
    const near = curveSideAt(x, y);
    if (near && !draw) {
      active = near;
      return;
    }
    const at = draw && y > RULER ? pointAt(active, x, y) : null;
    if (at) {
      let index = 0;
      doc.edit("Add fade point", (p) => {
        const f = live(p, active).fade;
        const base = f.curve === "custom" ? (f.points ?? []) : seedPoints(f.curve);
        const pts = [...base.filter(([t]) => Math.abs(t - at[0]) > 0.06).map(([t, g]): [number, number] => [t, g]), at].sort((a, b) => a[0] - b[0]);
        index = pts.findIndex((q) => q === at);
        f.points = pts;
        f.curve = "custom";
        linked(p, active);
      });
      drag = { kind: "point", index, started: true };
      hoverPoint = index;
      return;
    }
    drag = { kind: "pan", x0: x, start0: view.start };
    cursor = "grabbing";
  }

  function begin(d: { started: boolean }, label: string) {
    if (d.started) return;
    doc.edit(label, () => {});
    d.started = true;
  }

  function onMove(e: PointerEvent) {
    const { x, y } = local(e);
    hoverS = y > RULER ? sOf(x) : null;
    if (!drag) {
      const r = rulerHit(x, y);
      hoverPoint = pointIndexAt(x, y);
      cursor = r ? "ew-resize" : hoverPoint != null ? "grab" : draw && pointAt(active, x, y) ? "crosshair" : "default";
      return;
    }
    const p = doc.project;
    switch (drag.kind) {
      case "pan":
        view.start = drag.start0 - (x - drag.x0) * view.spp;
        return;
      case "point": {
        const at = pointAt(active, x, y, true);
        if (!at) return;
        begin(drag, "Move fade point");
        const f = live(p, active).fade;
        const pts = f.points ?? [];
        const i = drag.index;
        const lo = (i > 0 ? pts[i - 1][0] : 0) + 2 * MIN_GAP;
        const hi = (i + 1 < pts.length ? pts[i + 1][0] : 1) - 2 * MIN_GAP;
        pts[i] = [Math.max(lo, Math.min(hi, at[0])), at[1]];
        linked(p, active);
        break;
      }
      case "length": {
        begin(drag, "Fade length");
        const ds = sOf(x) - drag.s0;
        setLength(p, drag.side, drag.len0 + (drag.side === "out" ? -ds : ds));
        linked(p, drag.side);
        break;
      }
      case "centre":
        begin(drag, "Move crossfade");
        roll(p, drag.orig, sOf(x) - drag.s0);
        break;
    }
    doc.changed();
  }

  function onUp(e: PointerEvent) {
    if (canvas.hasPointerCapture(e.pointerId)) canvas.releasePointerCapture(e.pointerId);
    drag = null;
    cursor = "default";
  }

  function onDouble(e: MouseEvent) {
    const { x, y } = local(e);
    const i = pointIndexAt(x, y);
    if (i != null) removePoint(i);
  }

  function onWheel(e: WheelEvent) {
    e.preventDefault();
    const { x } = local(e);
    if (Math.abs(e.deltaX) > Math.abs(e.deltaY) || e.shiftKey) view.start += (e.shiftKey ? e.deltaY : e.deltaX) * view.spp;
    else zoom(Math.exp(e.deltaY * 0.01), x);
  }

  // Auditioning: the player gets a rewritten copy of the project while it lasts.

  function rewrite(p: Project): Project {
    const a = p.clips.find((c) => c.id === ids.out);
    const b = p.clips.find((c) => c.id === ids.in);
    if (bypass) {
      if (a && b) {
        const cut = Math.round((end(a) + b.position) / 2);
        a.length = cut - a.position;
        const d = cut - b.position;
        b.position += d;
        b.offset += d;
        b.length -= d;
        a.fade_out.length = 0;
        b.fade_in.length = 0;
      } else if (a) a.fade_out.length = 0;
      else if (b) b.fade_in.length = 0;
    }
    if (solo === "out" && b) b.muted = true;
    if (solo === "in" && a) a.muted = true;
    return p;
  }

  const range = $derived.by((): [number, number] => {
    const from = Math.max(0, Math.round(region.a - (app.settings.fadePre || 0) * RATE));
    return [from, Math.max(from + SPF, Math.round(region.b + (app.settings.fadePost || 0) * RATE))];
  });

  async function play() {
    app.audition = rewrite;
    await app.push(doc);
    const [from, to] = range;
    doc.playhead = from;
    api.setLoop(loop ? [from, to] : null);
    // The stop point only counts once the loop is switched off.
    api.play(from, to);
    app.playing = true;
    auditioning = true;
    startedAt = performance.now();
  }

  function stop() {
    if (auditioning) app.stop();
    auditioning = false;
    if (app.audition) {
      app.audition = null;
      app.push(doc);
    }
    api.setLoop(doc.cycle && doc.loop ? doc.loop : null);
  }

  function togglePlay() {
    if (auditioning) stop();
    else play();
  }

  /** Applies a change to what is heard: at once if playing, otherwise by starting playback. */
  function hear() {
    if (auditioning) app.push(doc);
    else play();
  }

  function toggleSolo(s: Side) {
    if (!cross) return;
    solo = solo === s ? "both" : s;
    hear();
  }

  function toggleBypass() {
    bypass = !bypass;
    hear();
  }

  function toggleLoop() {
    loop = !loop;
    if (auditioning) api.setLoop(loop ? range : null);
  }

  // A finished pass or a stop from elsewhere ends the audition and gives the player back the real project.
  $effect(() => {
    if (auditioning && !app.playing && performance.now() - startedAt > 400) stop();
  });

  $effect(() => {
    const r = range;
    if (auditioning && loop) api.setLoop(r);
  });

  // Closing.

  function close() {
    stop();
    app.fades = null;
    app.dialog = null;
  }

  function cancel() {
    const changed = doc.undoStack.length !== startDepth || JSON.stringify(doc.snapshot) !== startJson;
    close();
    if (changed) {
      doc.project = JSON.parse(startJson);
      doc.undoStack.length = Math.min(doc.undoStack.length, startDepth);
      doc.redoStack = [];
      doc.changed();
    }
  }

  $effect(() => {
    if (!outClip && !inClip) close();
  });

  function onKey(e: KeyboardEvent) {
    if (e.metaKey || e.ctrlKey) return;
    const t = e.target as HTMLElement;
    if (e.key === "Escape") {
      e.preventDefault();
      cancel();
      return;
    }
    if (["INPUT", "TEXTAREA", "SELECT"].includes(t.tagName)) {
      if (e.key === "Enter") t.blur();
      return;
    }
    if (e.key === "Enter" && t.tagName === "BUTTON") return;
    const k = e.key.length === 1 ? e.key.toLowerCase() : e.key;
    const actions: Record<string, () => void> = {
      " ": togglePlay,
      o: () => toggleSolo("out"),
      i: () => toggleSolo("in"),
      b: toggleBypass,
      l: toggleLoop,
      d: () => (draw = !draw),
      "1": () => ids.out != null && (active = "out"),
      "2": () => ids.in != null && (active = "in"),
      "=": () => zoom(0.6),
      "+": () => zoom(0.6),
      "-": () => zoom(1 / 0.6),
      "0": fit,
      Enter: close,
      ArrowLeft: () => nudge(e.shiftKey ? -10 : -1),
      ArrowRight: () => nudge(e.shiftKey ? 10 : 1),
    };
    const f = actions[k];
    if (f) {
      e.preventDefault();
      f();
    }
  }

  onMount(() => {
    const ro = new ResizeObserver(() => {
      const w = host.clientWidth;
      if (w && w !== width) {
        const first = !ready;
        width = w;
        if (first) fit();
        ready = true;
      }
    });
    ro.observe(host);
    setTimeout(() => host.focus());
    return () => {
      ro.disconnect();
      clearTimeout(waveTimer);
      cancelAnimationFrame(frame);
      if (auditioning || app.audition) stop();
    };
  });

  // Readouts and fields.

  const ms = (samples: number) => Number(((samples / RATE) * 1000).toFixed(1));
  const frames = (samples: number) => Number((samples / SPF).toFixed(2));
  const dbText = (g: number) => `${fmtDb(db(g))} dB`;

  const readout = $derived.by(() => {
    if (hoverS == null) return null;
    const s = hoverS;
    return {
      at: fmtOffset(((s - region.centre) / RATE) * 1000),
      out: ids.out != null ? dbText(sideGain("out", s)) : null,
      in: ids.in != null ? dbText(sideGain("in", s)) : null,
      sum: cross ? dbText(sumGain(s)) : null,
    };
  });

  const title = cross ? "Crossfade" : ids.out != null ? "Fade out" : "Fade in";
  const SIDE_LABEL: Record<Side, string> = { out: "Outgoing", in: "Incoming" };
</script>

<svelte:window onkeydown={onKey} />

<Dialog {title} onclose={cancel} width={1040}>
  <div class="editor">
    <p class="names">
      {#if outClip}<span class="out">{outClip.name}</span>{/if}
      {#if cross}<span class="arrow">into</span>{/if}
      {#if inClip}<span class="in">{inClip.name}</span>{/if}
    </p>

    <div class="bar">
      {#if cross}
        <div class="seg" role="group" aria-label="Side to edit">
          {#each sides as s (s)}
            <button class={s} class:on={active === s} onclick={() => (active = s)} title="Edit the {SIDE_LABEL[s].toLowerCase()} side ({s === 'out' ? 1 : 2})">{SIDE_LABEL[s]}</button>
          {/each}
        </div>
      {/if}
      <button class="tool" class:on={draw} onclick={() => (draw = !draw)} title="Draw: click to add a point, drag to move it, double-click or Alt-click to remove it (D)">
        <Icon name="pen" size={14} /> Draw
      </button>
      {#if cross}
        <div class="seg" role="group" aria-label="Sum shown">
          <button class:on={sum === "power"} onclick={() => (sum = "power")} title="Sum the sides' power: flat for uncorrelated material">Power sum</button>
          <button class:on={sum === "amplitude"} onclick={() => (sum = "amplitude")} title="Sum the sides' amplitude: flat for identical, in-phase material">Amplitude sum</button>
        </div>
      {/if}
      <span class="grow"></span>
      <span class="readout mono" aria-live="off">
        {#if readout}
          <span>{readout.at}</span>
          {#if readout.out}<span class="out">Out {readout.out}</span>{/if}
          {#if readout.in}<span class="in">In {readout.in}</span>{/if}
          {#if readout.sum}<span>Sum {readout.sum}</span>{/if}
        {:else}
          <span class="faint">Point at the curves to read their gain</span>
        {/if}
      </span>
      <button class="ghost icon" title="Zoom out (-)" onclick={() => zoom(1 / 0.6)}><Icon name="zoomout" /></button>
      <button class="ghost icon" title="Zoom in (=)" onclick={() => zoom(0.6)}><Icon name="zoomin" /></button>
      <button class="ghost icon" title="Fit the fade (0)" onclick={fit}><Icon name="fit" /></button>
    </div>

    <div class="canvas" bind:this={host} tabindex="-1" role="application" aria-label="Fade curves" style:cursor={cursor}>
      <canvas
        bind:this={canvas}
        style:width="{width}px"
        style:height="{HEIGHT}px"
        onpointerdown={onDown}
        onpointermove={onMove}
        onpointerup={onUp}
        onpointercancel={onUp}
        onpointerleave={() => (hoverS = null)}
        ondblclick={onDouble}
        onwheel={onWheel}
      ></canvas>
    </div>

    <div class="sides" class:two={cross}>
      {#each sides as s (s)}
        {@const f = fadeOf(s)}
        {@const c = clipOf(s)}
        {#if f && c}
          <section class="side {s}" class:active={active === s}>
            <header>
              <span class="sw"></span>
              <strong>{cross ? SIDE_LABEL[s] : s === "out" ? "Fade out" : "Fade in"}</strong>
              <span class="curve-name">{curveLabel(f.curve)}{f.curve === "custom" ? `, ${f.points?.length ?? 0} ${f.points?.length === 1 ? "point" : "points"}` : ""}</span>
            </header>
            <div class="presets" role="group" aria-label="{SIDE_LABEL[s]} curve">
              {#each PRESETS as pr (pr.curve)}
                <button class="preset" class:on={f.curve === pr.curve} title={pr.label} aria-label={pr.label} onclick={() => choosePreset(s, pr.curve)}>
                  <CurveIcon fade={{ length: 1, curve: pr.curve }} out={s === "out"} />
                </button>
              {/each}
              <button class="preset" class:on={f.curve === "custom"} title="Custom: draw the curve" aria-label="Custom" onclick={() => makeCustom(s)}>
                <CurveIcon fade={{ length: 1, curve: "custom", points: f.points?.length ? f.points : seedPoints(f.curve) }} out={s === "out"} />
                <Icon name="pen" size={10} />
              </button>
            </div>
            <div class="fields">
              <label>Length (ms)
                <input type="number" min="0" step="10" value={ms(f.length)} onchange={(e) => editLength(s, (Number(e.currentTarget.value) / 1000) * RATE)} />
              </label>
              <label>CD frames
                <input type="number" min="0" step="1" value={frames(f.length)} onchange={(e) => editLength(s, Number(e.currentTarget.value) * SPF)} />
              </label>
            </div>
          </section>
        {/if}
        {#if cross && s === "out"}
          <div class="link">
            <button class="ghost icon" class:on={link} onclick={toggleLink} title={link ? "Sides linked: editing one mirrors the other" : "Link the sides for a symmetric crossfade"} aria-pressed={link}>
              <Icon name="link" />
            </button>
          </div>
        {/if}
      {/each}
    </div>

    {#if cross}
      <div class="xfade">
        <label>Overlap (ms)
          <input type="number" min="0" step="10" value={ms(overlap)} onchange={(e) => setOverlap((Number(e.currentTarget.value) / 1000) * RATE)} />
        </label>
        <label>CD frames
          <input type="number" min="0" step="1" value={frames(overlap)} onchange={(e) => setOverlap(Number(e.currentTarget.value) * SPF)} />
        </label>
        <div class="centre">
          <span>Centre</span>
          <div class="nudge">
            <button title="Move the crossfade one CD frame earlier (Left, Shift for ten)" onclick={() => nudge(-1)}>◀</button>
            <span class="mono">{fmtOffset(((region.centre - startCentre) / RATE) * 1000)}</span>
            <button title="Move the crossfade one CD frame later (Right, Shift for ten)" onclick={() => nudge(1)}>▶</button>
          </div>
        </div>
        <p class="hint">Overlap and centre use the audio beyond each clip's edge; the music stays where it is on the disc. Drag the diamond on the ruler to move the crossfade.</p>
      </div>
    {/if}

    <div class="audition">
      <button class="primary play" onclick={togglePlay} title="Play through the fade (Space)">
        <Icon name={auditioning ? "stop" : "play"} size={12} />
        {auditioning ? "Stop" : "Play"}
      </button>
      {#if cross}
        <button class="out" class:on={solo === "out"} onclick={() => toggleSolo("out")} title="Hear only the outgoing side (O)">Outgoing only</button>
        <button class="in" class:on={solo === "in"} onclick={() => toggleSolo("in")} title="Hear only the incoming side (I)">Incoming only</button>
      {/if}
      <button class:on={bypass} onclick={toggleBypass} title={cross ? "Compare with a straight cut at the centre (B)" : "Compare with no fade (B)"}>Bypass fades</button>
      <button class:on={loop} onclick={toggleLoop} title="Loop the audition; edits are heard on the next pass (L)"><Icon name="cycle" size={13} /> Loop</button>
      <span class="grow"></span>
      <label class="roll">Pre-roll
        <input type="number" min="0" max="30" step="0.5" bind:value={app.settings.fadePre} onchange={() => app.saveSettings()} /> s
      </label>
      <label class="roll">Post-roll
        <input type="number" min="0" max="30" step="0.5" bind:value={app.settings.fadePost} onchange={() => app.saveSettings()} /> s
      </label>
    </div>
  </div>

  {#snippet footer()}
    <span class="keys">Space play · O, I solo · B bypass · L loop · D draw · 1, 2 side{cross ? " · Left, Right move" : ""}</span>
    <button onclick={cancel}>Cancel</button>
    <button class="primary" onclick={close}>Done</button>
  {/snippet}
</Dialog>

<style>
  .editor {
    --fe-out: oklch(0.8 0.13 160);
    --fe-in: var(--accent);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  :global([data-theme="light"]) .editor {
    --fe-out: oklch(0.56 0.13 160);
  }
  .out {
    --tint: var(--fe-out);
  }
  .in {
    --tint: var(--fe-in);
  }
  .names {
    display: flex;
    gap: 8px;
    align-items: baseline;
    margin: -6px 0 0;
    color: var(--muted);
    font-size: 12px;
  }
  .names .out,
  .names .in {
    color: var(--tint);
    font-weight: 500;
  }
  .bar,
  .audition {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .grow {
    flex: 1;
  }
  .seg {
    display: inline-flex;
  }
  .seg button {
    border-radius: 0;
  }
  .seg button:first-child {
    border-radius: var(--radius-s) 0 0 var(--radius-s);
  }
  .seg button:last-child {
    border-radius: 0 var(--radius-s) var(--radius-s) 0;
    margin-left: -1px;
  }
  button.on {
    background: var(--accent-soft);
    border-color: var(--accent);
  }
  .seg button.out.on,
  .audition button.out.on,
  .audition button.in.on,
  .seg button.in.on {
    background: color-mix(in srgb, var(--tint) 18%, transparent);
    border-color: var(--tint);
  }
  .tool,
  .audition button {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .readout {
    display: flex;
    gap: 12px;
    font-size: 11px;
    white-space: nowrap;
  }
  .readout .out,
  .readout .in {
    color: var(--tint);
  }
  .faint {
    color: var(--faint);
  }
  .mono {
    font-family: var(--mono);
  }
  .canvas {
    border: 1px solid var(--line-strong);
    border-radius: var(--radius);
    overflow: hidden;
    outline: none;
    touch-action: none;
  }
  canvas {
    display: block;
  }
  .sides {
    display: grid;
    grid-template-columns: 1fr;
    gap: 8px;
  }
  .sides.two {
    grid-template-columns: 1fr auto 1fr;
  }
  .side {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background: var(--panel);
  }
  .side.active {
    border-color: color-mix(in srgb, var(--tint) 60%, var(--line));
  }
  .side header {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12px;
  }
  .sw {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--tint);
  }
  .curve-name {
    color: var(--muted);
  }
  .presets {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .preset {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    padding: 3px 6px;
    color: var(--muted);
  }
  .preset.on {
    color: var(--tint);
    background: color-mix(in srgb, var(--tint) 14%, transparent);
    border-color: var(--tint);
  }
  .fields,
  .xfade {
    display: flex;
    gap: 8px;
    align-items: flex-end;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 3px;
    font-size: 12px;
    color: var(--muted);
  }
  label input {
    width: 110px;
    color: var(--text);
  }
  .link {
    display: grid;
    place-items: center;
  }
  .centre {
    display: flex;
    flex-direction: column;
    gap: 3px;
    font-size: 12px;
    color: var(--muted);
  }
  .nudge {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--text);
  }
  .nudge .mono {
    min-width: 72px;
    text-align: center;
    font-size: 12px;
  }
  .xfade .hint {
    flex: 1;
    margin: 0 0 4px 8px;
    color: var(--faint);
    font-size: 12px;
  }
  .roll {
    flex-direction: row;
    align-items: center;
    gap: 6px;
  }
  .roll input {
    width: 60px;
  }
  .play {
    min-width: 80px;
    justify-content: center;
  }
  .keys {
    margin-right: auto;
    align-self: center;
    color: var(--faint);
    font-size: 12px;
  }
</style>
