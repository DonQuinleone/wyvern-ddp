<script lang="ts">
  import { onMount } from "svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import { revealItemInDir } from "@tauri-apps/plugin-opener";
  import { api } from "../lib/api";
  import { app } from "../lib/store.svelte";
  import { addTrack, deleteTracks, startsDisc } from "../lib/tracks";
  import { msf, SPF, RATE } from "../lib/time";
  import { trackColor } from "../lib/colors";
  import type { Clip } from "../lib/types";
  import { fadePair, fadeShape, type Shape } from "../lib/fades";
  import ContextMenu, { type MenuItem } from "./ContextMenu.svelte";

  const RULER = 26;
  const FLAGS = 24;
  const TOP = RULER + FLAGS;
  const EDGE = 6;
  // The clip gain line spans the inspector's range, top to bottom of the waveform area.
  const GAIN_MAX = 24;
  const GAIN_MIN = -60;

  let host: HTMLDivElement;
  let canvas: HTMLCanvasElement;
  let width = $state(800);
  let height = $state(300);
  let waveVersion = $state(0);
  const waves = new Map<string, Int8Array>();
  const loading = new Set<string>();
  let hover = $state<string>("");
  let menu = $state<{ x: number; y: number; items: MenuItem[] } | null>(null);
  /** The clip whose gain line is being dragged, for the readout. */
  let gainDrag = $state<number | null>(null);

  const doc = $derived(app.doc);
  // Lanes share the available height, so a single-lane disc gets a tall, readable waveform.
  const LANE = $derived(Math.min(220, Math.max(104, Math.floor((height - RULER - FLAGS - 8) / Math.max(1, doc?.project.lanes.length ?? 1)))));

  function waveKey(id: number) {
    const s = doc?.project.sources.find((s) => s.id === id);
    return s ? `${s.converted ?? s.path}|${s.channel_map}|${s.raw_offset ?? ""}` : "";
  }

  function ensureWave(id: number) {
    const s = doc?.project.sources.find((s) => s.id === id);
    if (!s) return;
    const key = waveKey(id);
    if (waves.has(key) || loading.has(key)) return;
    loading.add(key);
    api
      .waveform($state.snapshot(s))
      .then((buf) => {
        waves.set(key, new Int8Array(buf));
        waveVersion++;
      })
      .catch((e) => app.notify("error", `Waveform: ${e}`))
      .finally(() => loading.delete(key));
  }

  const xOf = (s: number) => (s - doc!.view.start) / doc!.view.spp;
  const sOf = (x: number) => doc!.view.start + x * doc!.view.spp;
  const laneY = (i: number) => TOP + i * LANE;
  /** Height of the waveform area of a clip, below its 16-pixel header. */
  const waveH = () => LANE - 9 - 18;
  const gainY = (gain: number, top: number) => top + 16 + (waveH() * (GAIN_MAX - Math.max(GAIN_MIN, Math.min(GAIN_MAX, gain)))) / (GAIN_MAX - GAIN_MIN);

  function cssVar(name: string) {
    return getComputedStyle(host).getPropertyValue(name).trim();
  }

  function clipGainAt(c: Clip, pos: number, fadeIn: Shape, fadeOut: Shape) {
    const rel = pos - c.position;
    let g = 10 ** (c.gain_db / 20);
    if (c.fade_in.length > 0 && rel < c.fade_in.length) g *= fadeIn(rel / c.fade_in.length);
    const fromEnd = c.length - rel;
    if (c.fade_out.length > 0 && fromEnd < c.fade_out.length) g *= fadeOut(fromEnd / c.fade_out.length);
    return g;
  }

  function tickStep(spp: number) {
    const secPerPx = spp / RATE;
    const steps = [1 / 75, 5 / 75, 15 / 75, 0.5, 1, 2, 5, 10, 15, 30, 60, 120, 300, 600];
    return steps.find((s) => s / secPerPx >= 90) ?? 600;
  }

  function draw() {
    if (!doc || !canvas) return;
    const dpr = window.devicePixelRatio || 1;
    if (canvas.width !== width * dpr || canvas.height !== height * dpr) {
      canvas.width = width * dpr;
      canvas.height = height * dpr;
    }
    const g = canvas.getContext("2d")!;
    g.setTransform(dpr, 0, 0, dpr, 0, 0);
    const c = {
      bg: cssVar("--bg"),
      panel: cssVar("--panel"),
      sunken: cssVar("--sunken"),
      line: cssVar("--line"),
      strong: cssVar("--line-strong"),
      text: cssVar("--text"),
      muted: cssVar("--muted"),
      faint: cssVar("--faint"),
      accent: cssVar("--accent"),
      play: cssVar("--playhead"),
      wave: cssVar("--wave"),
      error: cssVar("--error"),
    };
    const p = doc.project;
    const { spp } = doc.view;
    g.clearRect(0, 0, width, height);
    g.fillStyle = c.sunken;
    g.fillRect(0, TOP, width, height - TOP);

    // Track regions tinted behind the lanes, so the program structure reads at a glance.
    p.tracks.forEach((t, i) => {
      const a = xOf((t.pregap ?? t.start) * SPF);
      const s = xOf(t.start * SPF);
      const e = xOf(doc.trackEnd(i) * SPF);
      if (e < 0 || a > width) return;
      g.fillStyle = trackColor(i, 0.07);
      g.fillRect(s, TOP, e - s, height - TOP);
      if (t.pregap != null && s > a) {
        g.fillStyle = trackColor(i, 0.03);
        g.fillRect(a, TOP, s - a, height - TOP);
      }
    });
    const endX = xOf(p.end * SPF);
    if (endX < width) {
      g.fillStyle = "rgba(0,0,0,0.18)";
      g.fillRect(Math.max(0, endX), TOP, width - endX, height - TOP);
    }

    // Lane separators.
    p.lanes.forEach((_, i) => {
      g.fillStyle = c.line;
      g.fillRect(0, laneY(i + 1) - 1, width, 1);
    });

    // Clips.
    for (const clip of p.clips) {
      const li = p.lanes.findIndex((l) => l.id === clip.lane);
      if (li < 0) continue;
      const x0 = xOf(clip.position);
      const x1 = xOf(clip.position + clip.length);
      if (x1 < 0 || x0 > width) continue;
      const y = laneY(li) + 4;
      const h = LANE - 9;
      const selected = doc.selection.kind === "clips" && doc.selection.ids.includes(clip.id);
      const muted = clip.muted || p.lanes[li].muted;
      const ti = doc.trackAt(Math.floor(clip.position / SPF));
      g.save();
      g.beginPath();
      g.roundRect(x0, y, Math.max(1, x1 - x0), h, 4);
      g.fillStyle = ti >= 0 ? trackColor(ti, muted ? 0.06 : 0.16) : c.panel;
      g.fill();
      g.clip();
      const shapeIn = fadeShape(clip.fade_in);
      const shapeOut = fadeShape(clip.fade_out);
      const key = waveKey(clip.source);
      const w = waves.get(key);
      if (!w) ensureWave(clip.source);
      else {
        g.fillStyle = muted ? c.faint : c.wave;
        const half = (h - 18) / 2;
        const mids = [y + 16 + half / 2, y + 16 + half * 1.5];
        const blocks = w.length / 4;
        const xa = Math.max(0, Math.floor(x0));
        const xb = Math.min(width, Math.ceil(x1));
        for (let x = xa; x < xb; x++) {
          const t0 = sOf(x);
          const src0 = clip.offset + (t0 - clip.position);
          const b0 = Math.max(0, Math.floor(src0 / 256));
          const b1 = Math.min(blocks, Math.max(b0 + 1, Math.floor((src0 + spp) / 256)));
          if (b0 >= blocks) break;
          const gain = clipGainAt(clip, t0, shapeIn, shapeOut) * doc.view.amp;
          for (let ch = 0; ch < 2; ch++) {
            let lo = 127,
              hi = -128;
            for (let b = b0; b < b1; b++) {
              lo = Math.min(lo, w[b * 4 + ch * 2]);
              hi = Math.max(hi, w[b * 4 + ch * 2 + 1]);
            }
            const top = Math.max(-1, Math.min(1, (hi / 127) * gain));
            const bot = Math.max(-1, Math.min(1, (lo / 127) * gain));
            const yy = mids[ch];
            g.fillRect(x, yy - (top * half) / 2, 1, Math.max(1, ((top - bot) * half) / 2));
          }
        }
      }
      // Fade curves.
      g.strokeStyle = c.text;
      g.globalAlpha = 0.55;
      g.lineWidth = 1;
      for (const [fade, isIn] of [
        [clip.fade_in, true],
        [clip.fade_out, false],
      ] as const) {
        if (fade.length <= 0) continue;
        g.beginPath();
        const n = 32;
        for (let k = 0; k <= n; k++) {
          const t = k / n;
          const pos = isIn ? clip.position + t * fade.length : clip.position + clip.length - fade.length + t * fade.length;
          const gv = (isIn ? shapeIn : shapeOut)(isIn ? t : 1 - t);
          const yy = y + 16 + (h - 18) * (1 - gv);
          if (k === 0) g.moveTo(xOf(pos), yy);
          else g.lineTo(xOf(pos), yy);
        }
        g.stroke();
      }
      // Gain line.
      const gy = Math.round(gainY(clip.gain_db, y)) + 0.5;
      g.fillStyle = gainDrag === clip.id ? c.accent : c.text;
      g.globalAlpha = gainDrag === clip.id ? 1 : 0.3;
      g.fillRect(x0, gy - 0.5, x1 - x0, 1);
      g.globalAlpha = 1;
      if (gainDrag === clip.id) {
        const text = `${clip.gain_db > 0 ? "+" : ""}${clip.gain_db.toFixed(1)} dB`;
        g.font = "500 11px 'IBM Plex Mono'";
        const tw = g.measureText(text).width + 10;
        const tx = Math.max(x0, 0) + 7;
        const ty = gy - 20 < y + 16 ? gy + 4 : gy - 20;
        g.fillStyle = c.accent;
        g.beginPath();
        g.roundRect(tx, ty, tw, 16, 3);
        g.fill();
        g.fillStyle = "#11131a";
        g.fillText(text, tx + 5, ty + 12);
      }
      g.restore();
      // Clip header.
      g.fillStyle = muted ? c.faint : c.text;
      g.font = "500 11px 'IBM Plex Sans'";
      const label = `${clip.name}${clip.gain_db ? `  ${clip.gain_db > 0 ? "+" : ""}${clip.gain_db.toFixed(1)} dB` : ""}${clip.muted ? "  muted" : ""}`;
      g.save();
      g.beginPath();
      g.rect(x0, y, x1 - x0, 16);
      g.clip();
      g.fillText(label, Math.max(x0, 0) + 7, y + 12);
      g.restore();
      g.strokeStyle = selected ? c.accent : c.strong;
      g.lineWidth = selected ? 2 : 1;
      g.beginPath();
      g.roundRect(x0 + 0.5, y + 0.5, Math.max(1, x1 - x0 - 1), h - 1, 4);
      g.stroke();
      // Fade handles.
      if (selected) {
        g.fillStyle = c.accent;
        for (const hx of [x0 + xOfLen(clip.fade_in.length), x1 - xOfLen(clip.fade_out.length)]) {
          g.beginPath();
          g.arc(hx, y + 16, 4, 0, Math.PI * 2);
          g.fill();
        }
      }
    }

    // Loop range.
    if (doc.loop) {
      const a = xOf(doc.loop[0]);
      const b = xOf(doc.loop[1]);
      g.fillStyle = doc.cycle ? "rgba(143,156,255,0.10)" : "rgba(143,156,255,0.05)";
      g.fillRect(a, TOP, b - a, height - TOP);
    }

    // Ruler.
    g.fillStyle = c.panel;
    g.fillRect(0, 0, width, TOP);
    if (doc.loop) {
      g.fillStyle = doc.cycle ? c.accent : c.strong;
      g.globalAlpha = doc.cycle ? 0.5 : 0.6;
      g.fillRect(xOf(doc.loop[0]), 2, xOf(doc.loop[1]) - xOf(doc.loop[0]), 6);
      g.globalAlpha = 1;
    }
    const step = tickStep(spp);
    const stepS = step * RATE;
    const first = Math.floor(sOf(0) / stepS) * stepS;
    g.font = "11px 'IBM Plex Mono'";
    for (let s = first; s < sOf(width); s += stepS) {
      const x = Math.round(xOf(s)) + 0.5;
      g.fillStyle = c.strong;
      g.fillRect(x, RULER - 9, 1, 9);
      for (let k = 1; k < 4; k++) g.fillRect(Math.round(xOf(s + (stepS * k) / 4)), RULER - 4, 1, 4);
      g.fillStyle = c.muted;
      const f = Math.round(s / SPF);
      const label = step < 1 ? msf(f) : msf(f).slice(0, 5);
      g.fillText(label, x + 4, 14);
    }
    g.fillStyle = c.line;
    g.fillRect(0, RULER - 0.5, width, 1);
    g.fillRect(0, TOP - 1, width, 1);

    // Where each CD after the first begins: its first track's index 00.
    g.font = "600 11px 'IBM Plex Sans'";
    for (let k = 1; k < doc.discCount; k++) {
      const x = Math.round(xOf(doc.discStart(k) * SPF));
      g.fillStyle = c.text;
      g.fillRect(x - 1, RULER + 2, 2, height - RULER);
      const label = `CD ${k + 1}`;
      const w = g.measureText(label).width + 12;
      g.beginPath();
      g.roundRect(x - w, RULER + 3, w, FLAGS - 6, [4, 0, 0, 4]);
      g.fill();
      g.fillStyle = c.bg;
      g.fillText(label, x - w + 6, RULER + 16);
    }

    // Markers.
    p.tracks.forEach((t, i) => {
      const col = trackColor(i, 1);
      const selected = doc.selection.kind === "track" && doc.selection.index === i;
      if (t.pregap != null && t.pregap !== t.start) {
        const x = Math.round(xOf(t.pregap * SPF)) + 0.5;
        g.strokeStyle = col;
        g.setLineDash([3, 3]);
        g.beginPath();
        g.moveTo(x, RULER + 4);
        g.lineTo(x, height);
        g.stroke();
        g.setLineDash([]);
        g.fillStyle = col;
        g.beginPath();
        g.moveTo(x, RULER + 4);
        g.lineTo(x + 6, RULER + 4);
        g.lineTo(x, RULER + 12);
        g.fill();
      }
      const x = Math.round(xOf(t.start * SPF)) + 0.5;
      g.fillStyle = col;
      g.fillRect(x - 0.5, RULER + 2, selected ? 2 : 1.5, height - RULER - 2);
      const label = String(doc.trackNo(i));
      const w = g.measureText(label).width + 12;
      g.beginPath();
      g.roundRect(x, RULER + 3, w, FLAGS - 6, [0, 4, 4, 0]);
      g.fill();
      g.fillStyle = "#11131a";
      g.fillText(label, x + 6, RULER + 16);
      if (selected) {
        g.strokeStyle = c.text;
        g.lineWidth = 1;
        g.stroke();
      }
      t.indexes.forEach((ix, k) => {
        const xi = Math.round(xOf(ix * SPF)) + 0.5;
        g.fillStyle = col;
        g.globalAlpha = 0.8;
        g.fillRect(xi, RULER + 12, 1, height - RULER - 12);
        g.globalAlpha = 1;
        g.font = "10px 'IBM Plex Mono'";
        g.fillText(String(k + 2).padStart(2, "0"), xi + 3, RULER + 20);
        g.font = "600 11px 'IBM Plex Sans'";
      });
    });
    // End of disc.
    g.fillStyle = c.error;
    g.fillRect(endX - 1, RULER + 2, 2, height - RULER);
    g.beginPath();
    g.roundRect(endX - 30, RULER + 3, 30, FLAGS - 6, [4, 0, 0, 4]);
    g.fill();
    g.fillStyle = "#11131a";
    g.fillText("End", endX - 26, RULER + 16);

    // Playhead.
    const px = Math.round(xOf(doc.playhead)) + 0.5;
    g.fillStyle = c.play;
    g.fillRect(px - 0.75, 0, 1.5, height);
    g.beginPath();
    g.moveTo(px - 5, 0);
    g.lineTo(px + 5, 0);
    g.lineTo(px, 7);
    g.fill();
  }

  const xOfLen = (len: number) => len / doc!.view.spp;

  let frame = 0;
  function schedule() {
    if (frame) return;
    frame = requestAnimationFrame(() => {
      frame = 0;
      draw();
    });
  }

  $effect(() => {
    // Redraw on any change to what is drawn.
    void JSON.stringify(doc?.project);
    void doc?.view.start;
    void doc?.view.spp;
    void doc?.playhead;
    void doc?.selection;
    void doc?.loop;
    void doc?.cycle;
    void gainDrag;
    void waveVersion;
    void width;
    void height;
    void app.theme;
    schedule();
  });

  // Keep the playhead in view while playing.
  $effect(() => {
    if (!doc || !app.playing || !app.settings.followPlayhead) return;
    const x = xOf(doc.playhead);
    if (x > width * 0.92 || x < 0) doc.view.start = Math.max(0, doc.playhead - width * 0.1 * doc.view.spp);
  });

  onMount(() => {
    const ro = new ResizeObserver(() => {
      width = host.clientWidth;
      height = host.clientHeight;
    });
    ro.observe(host);
    return () => ro.disconnect();
  });

  export function zoom(factor: number, anchorX = width / 2) {
    if (!doc) return;
    const at = sOf(anchorX);
    const spp = Math.min(65536, Math.max(4, doc.view.spp * factor));
    doc.view.spp = spp;
    doc.view.start = Math.max(0, at - anchorX * spp);
  }

  /** Scrolls so a sample position is on screen, leaving some context before it. */
  export function reveal(s: number) {
    if (!doc) return;
    const x = xOf(s);
    if (x < width * 0.05 || x > width * 0.9) doc.view.start = Math.max(0, s - width * 0.2 * doc.view.spp);
  }

  export function zoomFit() {
    if (!doc) return;
    const total = Math.max(doc.project.end * SPF, doc.project.clips.reduce((m, c) => Math.max(m, c.position + c.length), 0), RATE * 30);
    doc.view.spp = Math.max(4, (total * 1.03) / Math.max(200, width));
    doc.view.start = 0;
  }

  // Interaction.

  type Hit =
    | { kind: "clip"; clip: Clip; part: "body" | "left" | "right" | "fade-in" | "fade-out" | "gain" }
    | { kind: "start" | "pregap"; track: number }
    | { kind: "index"; track: number; index: number }
    | { kind: "end" }
    | { kind: "ruler" }
    | { kind: "flags" }
    | { kind: "lane"; lane: number };

  function hitTest(x: number, y: number): Hit {
    const p = doc!.project;
    if (y < RULER) return { kind: "ruler" };
    const near = (frames: number) => Math.abs(xOf(frames * SPF) - x) <= 5;
    if (Math.abs(xOf(p.end * SPF) - x) <= 5 && y < TOP + 6) return { kind: "end" };
    for (let i = p.tracks.length - 1; i >= 0; i--) {
      const t = p.tracks[i];
      if (y < TOP + 6) {
        if (x >= xOf(t.start * SPF) - 3 && x <= xOf(t.start * SPF) + 22) return { kind: "start", track: i };
        if (t.pregap != null && near(t.pregap)) return { kind: "pregap", track: i };
      }
      for (let k = 0; k < t.indexes.length; k++) if (near(t.indexes[k]) && y < TOP + 6) return { kind: "index", track: i, index: k };
    }
    if (y < TOP) return { kind: "flags" };
    const li = Math.floor((y - TOP) / LANE);
    const lane = p.lanes[li];
    if (!lane) return { kind: "lane", lane: -1 };
    for (let k = p.clips.length - 1; k >= 0; k--) {
      const c = p.clips[k];
      if (c.lane !== lane.id) continue;
      const x0 = xOf(c.position);
      const x1 = xOf(c.position + c.length);
      if (x < x0 - 1 || x > x1 + 1) continue;
      const selected = doc!.selection.kind === "clips" && doc!.selection.ids.includes(c.id);
      const yTop = laneY(li) + 4;
      if (selected && Math.abs(y - (yTop + 16)) <= 7) {
        if (Math.abs(x - (x0 + xOfLen(c.fade_in.length))) <= 7) return { kind: "clip", clip: c, part: "fade-in" };
        if (Math.abs(x - (x1 - xOfLen(c.fade_out.length))) <= 7) return { kind: "clip", clip: c, part: "fade-out" };
      }
      if (x - x0 > EDGE && x1 - x > EDGE && Math.abs(y - gainY(c.gain_db, yTop)) <= 3) return { kind: "clip", clip: c, part: "gain" };
      if (x - x0 <= EDGE) return { kind: "clip", clip: c, part: "left" };
      if (x1 - x <= EDGE) return { kind: "clip", clip: c, part: "right" };
      return { kind: "clip", clip: c, part: "body" };
    }
    return { kind: "lane", lane: li };
  }

  function cursorFor(h: Hit): string {
    switch (h.kind) {
      case "clip":
        return h.part === "body" ? "grab" : h.part === "gain" ? "ns-resize" : "ew-resize";
      case "start":
      case "pregap":
      case "index":
      case "end":
        return "ew-resize";
      case "ruler":
        return "text";
      default:
        return "default";
    }
  }

  /** Snaps a timeline sample position to frames and, optionally, nearby edges. */
  function snap(s: number, exclude?: number): number {
    const p = doc!.project;
    if (app.settings.snapToEdges) {
      const tol = 8 * doc!.view.spp;
      const cands: number[] = [doc!.playhead];
      for (const c of p.clips) if (c.id !== exclude) cands.push(c.position, c.position + c.length);
      for (const m of doc!.markers()) cands.push(m * SPF);
      let best = s;
      let bd = tol;
      for (const c of cands) {
        if (Math.abs(c - s) < bd) {
          bd = Math.abs(c - s);
          best = c;
        }
      }
      if (best !== s) return best;
    }
    return app.settings.snapToFrames ? Math.round(s / SPF) * SPF : Math.round(s);
  }

  let drag: {
    hit: Hit;
    x0: number;
    y0: number;
    s0: number;
    moved: boolean;
    orig: string;
    alt: boolean;
  } | null = null;

  function local(e: PointerEvent | MouseEvent) {
    const r = canvas.getBoundingClientRect();
    return { x: e.clientX - r.left, y: e.clientY - r.top };
  }

  function onDown(e: PointerEvent) {
    if (!doc || e.button !== 0) return;
    menu = null;
    host.focus();
    const { x, y } = local(e);
    const hit = hitTest(x, y);
    canvas.setPointerCapture(e.pointerId);
    drag = { hit, x0: x, y0: y, s0: sOf(x), moved: false, orig: JSON.stringify(doc.snapshot), alt: e.altKey };
    if (hit.kind === "clip") {
      const ids = doc.selection.kind === "clips" ? doc.selection.ids : [];
      if ((e.shiftKey || e.metaKey) && hit.part !== "gain") {
        doc.selection = { kind: "clips", ids: ids.includes(hit.clip.id) ? ids.filter((i) => i !== hit.clip.id) : [...ids, hit.clip.id] };
      } else if (!ids.includes(hit.clip.id)) {
        doc.selection = { kind: "clips", ids: [hit.clip.id] };
      }
      if (hit.part === "gain") gainDrag = hit.clip.id;
    } else if (hit.kind === "start" || hit.kind === "pregap" || hit.kind === "index") {
      doc.selection = { kind: "track", index: hit.track };
      doc.rows = [hit.track];
    } else if (hit.kind === "ruler") {
      app.seek(snap(sOf(x)));
    } else if (hit.kind === "lane" || hit.kind === "flags") {
      doc.selection = { kind: "none" };
      app.seek(snap(sOf(x)));
    }
  }

  function onMove(e: PointerEvent) {
    if (!doc) return;
    const { x, y } = local(e);
    if (!drag) {
      hover = cursorFor(hitTest(x, y));
      return;
    }
    if (!drag.moved && Math.abs(x - drag.x0) < 3 && Math.abs(y - drag.y0) < 3) return;
    if (!drag.moved) {
      // One undo step per drag: record the state from before it started.
      doc.undoStack.push({ label: "Edit timeline", json: drag.orig });
      doc.redoStack = [];
      drag.moved = true;
    }
    const p = doc.project;
    const orig = JSON.parse(drag.orig) as typeof p;
    const ds = sOf(x) - drag.s0;
    const h = drag.hit;
    const toFrame = (s: number) => Math.round(s / SPF);
    switch (h.kind) {
      case "ruler": {
        const a = snap(Math.min(drag.s0, sOf(x)));
        const b = snap(Math.max(drag.s0, sOf(x)));
        doc.loop = b > a ? [a, b] : null;
        break;
      }
      case "clip": {
        const ids = doc.selection.kind === "clips" ? doc.selection.ids : [h.clip.id];
        const o = orig.clips.find((c) => c.id === h.clip.id)!;
        const c = p.clips.find((c) => c.id === h.clip.id)!;
        const src = p.sources.find((s) => s.id === c.source)!;
        if (h.part === "body") {
          const target = snap(o.position + ds, c.id);
          const delta = Math.max(-Math.min(...ids.map((id) => orig.clips.find((k) => k.id === id)!.position)), target - o.position);
          const li = Math.max(0, Math.min(p.lanes.length - 1, Math.floor((y - TOP) / LANE)));
          for (const id of ids) {
            const oc = orig.clips.find((k) => k.id === id)!;
            const cc = p.clips.find((k) => k.id === id)!;
            cc.position = oc.position + delta;
            if (ids.length === 1) cc.lane = p.lanes[li].id;
          }
          if (app.settings.ripple) {
            const end = o.position + o.length;
            for (const oc of orig.clips) {
              if (ids.includes(oc.id) || oc.position < end) continue;
              p.clips.find((k) => k.id === oc.id)!.position = oc.position + delta;
            }
          }
        } else if (h.part === "left") {
          const minPos = o.position - o.offset;
          const pos = Math.max(minPos, Math.min(o.position + o.length - SPF, snap(o.position + ds, c.id)));
          c.offset = o.offset + (pos - o.position);
          c.length = o.length - (pos - o.position);
          c.position = pos;
        } else if (h.part === "right") {
          const maxEnd = o.position + (src.length - o.offset);
          const end = Math.min(maxEnd, Math.max(o.position + SPF, snap(o.position + o.length + ds, c.id)));
          c.length = end - o.position;
          if (app.settings.ripple) {
            const d = end - (o.position + o.length);
            for (const oc of orig.clips) if (oc.id !== c.id && oc.position >= o.position + o.length) p.clips.find((k) => k.id === oc.id)!.position = oc.position + d;
          }
        } else if (h.part === "gain") {
          // Shift gives a tenth of a dB per pixel for fine changes.
          const perPx = e.shiftKey ? 0.1 : (GAIN_MAX - GAIN_MIN) / waveH();
          c.gain_db = Math.round(Math.max(GAIN_MIN, Math.min(GAIN_MAX, o.gain_db - (y - drag.y0) * perPx)) * 10) / 10;
        } else if (h.part === "fade-in") {
          c.fade_in.length = Math.max(0, Math.min(c.length - c.fade_out.length, Math.round(o.fade_in.length + ds)));
        } else {
          c.fade_out.length = Math.max(0, Math.min(c.length - c.fade_in.length, Math.round(o.fade_out.length - ds)));
        }
        break;
      }
      case "start": {
        const t = p.tracks[h.track];
        const ot = orig.tracks[h.track];
        const prevEnd = h.track > 0 ? Math.max(orig.tracks[h.track - 1].start, ...orig.tracks[h.track - 1].indexes) + 1 : 0;
        const next = h.track + 1 < p.tracks.length ? (orig.tracks[h.track + 1].pregap ?? orig.tracks[h.track + 1].start) - 1 : orig.end - 1;
        const firstIdx = ot.indexes.length ? ot.indexes[0] - 1 : next;
        const pause = ot.pregap != null ? ot.start - ot.pregap : 0;
        // The pause travels with its track unless Alt is held.
        const moveTogether = !drag.alt && ot.pregap != null && h.track > 0;
        const lo = moveTogether ? prevEnd + pause : Math.max(prevEnd, ot.pregap ?? 0);
        const f = Math.max(lo, Math.min(firstIdx, toFrame(snap(ot.start * SPF + ds))));
        t.start = f;
        if (moveTogether) t.pregap = f - pause;
        break;
      }
      case "pregap": {
        const t = p.tracks[h.track];
        const ot = orig.tracks[h.track];
        const prevEnd = h.track > 0 ? Math.max(orig.tracks[h.track - 1].start, ...orig.tracks[h.track - 1].indexes) + 1 : 0;
        t.pregap = Math.max(prevEnd, Math.min(ot.start, toFrame(snap(ot.pregap! * SPF + ds))));
        break;
      }
      case "index": {
        const t = p.tracks[h.track];
        const ot = orig.tracks[h.track];
        const lo = h.index > 0 ? ot.indexes[h.index - 1] + 1 : ot.start + 1;
        const hi = h.index + 1 < ot.indexes.length ? ot.indexes[h.index + 1] - 1 : doc.trackEnd(h.track) - 1;
        t.indexes[h.index] = Math.max(lo, Math.min(hi, toFrame(snap(ot.indexes[h.index] * SPF + ds))));
        break;
      }
      case "end": {
        const last = orig.tracks.at(-1);
        const lo = last ? Math.max(last.start, ...last.indexes) + 1 : 0;
        p.end = Math.max(lo, toFrame(snap(orig.end * SPF + ds)));
        break;
      }
      case "lane":
      case "flags":
        app.seek(snap(sOf(x)));
        break;
    }
    if (h.kind !== "ruler" && h.kind !== "lane" && h.kind !== "flags") doc.changed();
  }

  function onUp(e: PointerEvent) {
    if (!doc || !drag) return;
    canvas.releasePointerCapture(e.pointerId);
    gainDrag = null;
    if (drag.moved && drag.hit.kind !== "ruler" && drag.hit.kind !== "lane" && drag.hit.kind !== "flags") {
      doc.canUndo = true;
      doc.project.tracks.sort((a, b) => a.start - b.start);
    } else if (drag.moved) {
      // Ruler and seek drags are not edits.
    } else if (drag.hit.kind === "clip" && !e.shiftKey && !e.metaKey) {
      doc.selection = { kind: "clips", ids: [drag.hit.clip.id] };
      app.seek(snap(drag.s0));
    }
    drag = null;
  }

  function onWheel(e: WheelEvent) {
    if (!doc) return;
    e.preventDefault();
    if (e.ctrlKey || e.metaKey) {
      zoom(Math.exp(e.deltaY * 0.01), local(e).x);
      return;
    }
    if (e.altKey) {
      doc.view.amp = Math.min(16, Math.max(0.25, doc.view.amp * Math.exp(-e.deltaY * 0.01)));
      return;
    }
    const dx = e.shiftKey ? e.deltaY : e.deltaX;
    doc.view.start = Math.max(0, doc.view.start + dx * doc.view.spp);
  }

  function onDouble(e: MouseEvent) {
    if (!doc) return;
    const { x, y } = local(e);
    const h = hitTest(x, y);
    if (h.kind === "flags" || h.kind === "ruler") addTrackAt(Math.round(snap(sOf(x)) / SPF));
    if (h.kind === "clip") {
      doc.selection = { kind: "clips", ids: [h.clip.id] };
      const side = fadeSideAt(h.clip, h.part, sOf(x));
      if (side) app.editFades(h.clip.id, side);
    }
  }

  /** Which fade of a clip a double-click lands on: its handles, edges, fade regions or a crossfade overlap. */
  function fadeSideAt(c: Clip, part: string, s: number): "in" | "out" | null {
    const p = doc!.project;
    if (part === "fade-in" || part === "left") return "in";
    if (part === "fade-out" || part === "right") return "out";
    const prev = p.clips.find((k) => k.id === fadePair(p, c.id, "in").out);
    if (prev && s <= prev.position + prev.length) return "in";
    const next = p.clips.find((k) => k.id === fadePair(p, c.id, "out").in);
    if (next && s >= next.position) return "out";
    if (s - c.position < c.fade_in.length) return "in";
    if (c.position + c.length - s < c.fade_out.length) return "out";
    return null;
  }

  export function addTrackAt(frame: number) {
    if (!doc || doc.project.tracks.some((t) => t.start === frame || t.pregap === frame)) return;
    let index = -1;
    doc.edit("Add track", (p) => (index = addTrack(p, frame)));
    doc.selection = { kind: "track", index };
  }

  function onContext(e: MouseEvent) {
    if (!doc) return;
    e.preventDefault();
    const { x, y } = local(e);
    const h = hitTest(x, y);
    const at = Math.round(snap(sOf(x)) / SPF);
    const d = doc;
    let items: MenuItem[] = [];
    if (h.kind === "start" || h.kind === "pregap") {
      const i = h.track;
      const t = d.project.tracks[i];
      const k = d.discOf(i);
      items = [
        { label: `Play from track ${d.trackNo(i)}`, action: () => app.play(t.start * SPF) },
        { label: "Preview transition", disabled: i === 0, action: () => app.previewTransition(i) },
        { sep: true },
        t.pregap != null && i > 0
          ? { label: "Remove pause", disabled: d.isDiscFirst(i), action: () => d.edit("Remove pause", (p) => (p.tracks[i].pregap = null)) }
          : { label: "Add 2-second pause", disabled: i === 0, action: () => d.edit("Add pause", (p) => (p.tracks[i].pregap = Math.max(0, p.tracks[i].start - 150))) },
        { label: h.kind === "pregap" ? "Move pause start to the nearest clip edge" : "Move track start to the nearest clip edge", action: () => snapMarkerToEdge(i, h.kind) },
        { sep: true },
        { label: "Start a new CD here", disabled: d.isDiscFirst(i), action: () => d.startDisc(i) },
        { label: "Join with the previous CD", disabled: k === 0, action: () => d.joinDisc(k) },
        { label: "Join with the next CD", disabled: k + 1 >= d.discCount, action: () => d.joinDisc(k + 1) },
        { sep: true },
        { label: "Delete track marker", disabled: d.isDiscFirst(i), action: () => deleteTrack(i) },
      ];
    } else if (h.kind === "index") {
      items = [
        { label: "Move to the nearest clip edge", action: () => snapMarkerToEdge(h.track, "index", h.index) },
        { label: "Delete index", action: () => d.edit("Delete index", (p) => p.tracks[h.track].indexes.splice(h.index, 1)) },
      ];
    } else if (h.kind === "clip") {
      const c = h.clip;
      const under = d.playhead > c.position && d.playhead < c.position + c.length;
      const li = d.project.lanes.findIndex((l) => l.id === c.lane);
      const ids = d.selection.kind === "clips" && d.selection.ids.includes(c.id) ? d.selection.ids : [c.id];
      items = [
        { label: "Split at playhead", disabled: !under, action: () => splitAt([d.playhead]) },
        {
          label: "Split and start a track at playhead",
          disabled: !under,
          action: () => {
            splitAt([d.playhead]);
            addTrackAt(Math.round(d.playhead / SPF));
          },
        },
        { label: c.muted ? "Unmute clip" : "Mute clip", action: () => toggleMute(ids) },
        { label: "Edit fades…", action: () => app.editFades(c.id, fadeSideAt(c, h.part, sOf(x)) ?? (sOf(x) < c.position + c.length / 2 ? "in" : "out")) },
        { label: "Reset gain", disabled: !d.project.clips.some((k) => ids.includes(k.id) && k.gain_db !== 0), action: () => resetGain(ids) },
        { label: "Remove fades", disabled: !d.project.clips.some((k) => ids.includes(k.id) && (k.fade_in.length > 0 || k.fade_out.length > 0)), action: () => removeFades(ids) },
        { label: "Normalise…", action: () => (app.dialog = "normalize") },
        { sep: true },
        { label: "Move to the lane above", disabled: li <= 0, action: () => moveLane(ids, -1) },
        { label: "Move to the lane below", action: () => moveLane(ids, 1) },
        { label: "Copy", action: () => copyClips() },
        { sep: true },
        { label: "Replace audio file…", action: () => replaceFile(c.id) },
        { label: "Show in Finder", action: () => revealItemInDir(d.project.sources.find((s) => s.id === c.source)!.path).catch((e) => app.notify("error", String(e))) },
        { sep: true },
        { label: "Delete clip only", action: () => deleteClips(ids) },
        { label: "Delete clip and its track markers", action: () => deleteClips(ids, "markers") },
        { label: "Delete clip and close the gap", action: () => deleteClips(ids, "close") },
      ];
    } else {
      items = [
        { label: "Add track here", action: () => addTrackAt(at) },
        { label: "Add index here", disabled: d.trackAt(at) < 0, action: () => addIndexAt(at) },
        { label: "Move end of disc here", action: () => d.edit("Move end", (p) => (p.end = Math.max(at, 1))) },
        { sep: true },
        ...laneItems(h.kind === "lane" ? h.lane : -1),
      ];
    }
    menu = { x: e.clientX, y: e.clientY, items };
  }

  /** Menu items for lane li, or only Add lane when the click is on no lane. */
  function laneItems(li: number): MenuItem[] {
    const d = doc!;
    const lane = d.project.lanes[li];
    const add: MenuItem = { label: "Add lane", action: () => d.edit("Add lane", (p) => p.lanes.push({ id: p.next_id++, name: String(p.lanes.length + 1), muted: false })) };
    if (!lane) return [add];
    return [
      { label: lane.muted ? "Unmute lane" : "Mute lane", action: () => d.edit("Mute lane", (p) => (p.lanes[li].muted = !lane.muted)) },
      add,
      { label: "Remove lane", disabled: d.project.lanes.length < 2, action: () => removeLane(lane.id) },
    ];
  }

  function laneMenu(e: MouseEvent, li: number) {
    e.preventDefault();
    e.stopPropagation();
    menu = { x: e.clientX, y: e.clientY, items: laneItems(li) };
  }

  /** Removes a lane, asking first when it holds clips, which go with it. */
  async function removeLane(id: number) {
    if (!doc) return;
    const d = doc;
    const n = d.project.clips.filter((c) => c.lane === id).length;
    if (n) {
      const a = await app.choose({
        title: "Remove lane",
        message: [`This lane holds ${n === 1 ? "a clip" : `${n} clips`}. Removing the lane deletes ${n === 1 ? "it" : "them"} too.`],
        choices: [
          { id: "keep", label: "Cancel" },
          { id: "remove", label: n === 1 ? "Remove lane and clip" : "Remove lane and clips", primary: true },
        ],
      });
      if (a?.id !== "remove") return;
    }
    d.edit("Remove lane", (p) => {
      if (p.lanes.length < 2) return;
      p.clips = p.clips.filter((c) => c.lane !== id);
      p.lanes = p.lanes.filter((l) => l.id !== id);
      p.sources = p.sources.filter((s) => p.clips.some((c) => c.source === s.id));
    });
    if (n) d.selection = { kind: "none" };
  }

  export function addIndexAt(frame: number) {
    if (!doc) return;
    const i = doc.trackAt(frame);
    if (i < 0) return;
    const t = doc.project.tracks[i];
    if (frame <= t.start || t.indexes.includes(frame) || t.indexes.length >= 98) return;
    doc.edit("Add index", (p) => {
      p.tracks[i].indexes.push(frame);
      p.tracks[i].indexes.sort((a, b) => a - b);
    });
  }

  export function deleteTrack(i: number) {
    if (!doc) return;
    if (doc.isDiscFirst(i)) {
      app.notify("info", "The first track of a CD cannot be deleted.");
      return;
    }
    doc.edit("Delete track", (p) => deleteTracks(p, [i]));
    doc.selection = { kind: "none" };
  }

  /** Deletes clips; "markers" also removes the track markers and indexes over them, "close" also closes the gap. */
  export function deleteClips(ids: number[], mode: "clips" | "markers" | "close" = "clips") {
    if (!doc) return;
    doc.edit("Delete clip", (p) => {
      if (mode === "markers") {
        for (const g of p.clips.filter((c) => ids.includes(c.id))) {
          const f0 = Math.floor(g.position / SPF) - 75;
          const f1 = Math.ceil((g.position + g.length) / SPF);
          const inside = (f: number) => f >= f0 && f < f1;
          const kept = p.tracks.filter((t, i) => startsDisc(p, i) || !inside(t.start));
          if (kept.length) p.tracks = kept;
          for (const t of p.tracks) t.indexes = t.indexes.filter((x) => !inside(x));
        }
      }
      if (mode === "close") {
        // The span runs from the end of the previous clip on the lane, so the deleted clip's own
        // pause and track marker go with it and the following tracks keep their spacing.
        const gone = p.clips.filter((c) => ids.includes(c.id)).sort((a, b) => b.position - a.position);
        for (const g of gone) {
          const before = p.clips.filter((c) => c.lane === g.lane && c.id !== g.id && c.position + c.length <= g.position);
          const from = before.length ? Math.max(...before.map((c) => c.position + c.length)) : g.position;
          const to = g.position + g.length;
          const f0 = Math.ceil(from / SPF);
          const f1 = Math.round(to / SPF);
          const by = f1 - f0;
          const inside = (f: number) => f >= f0 && f < f1;
          const kept = p.tracks.filter((t, i) => startsDisc(p, i) || !inside(t.start));
          if (kept.length) p.tracks = kept;
          for (const t of p.tracks) t.indexes = t.indexes.filter((x) => !inside(x));
          for (const c of p.clips) if (c.lane === g.lane && c.position >= to) c.position -= by * SPF;
          for (const t of p.tracks) {
            if (t.start >= f1) t.start -= by;
            if (t.pregap != null && t.pregap >= f1) t.pregap -= by;
            t.indexes = t.indexes.map((x) => (x >= f1 ? x - by : x));
          }
          if (p.end >= f1) p.end -= by;
        }
      }
      p.clips = p.clips.filter((c) => !ids.includes(c.id));
      p.sources = p.sources.filter((s) => p.clips.some((c) => c.source === s.id));
    });
    doc.selection = { kind: "none" };
  }

  export function toggleMute(ids: number[]) {
    if (!doc || !ids.length) return;
    const on = !doc.project.clips.find((c) => c.id === ids[0])?.muted;
    doc.edit(on ? "Mute clip" : "Unmute clip", (p) => p.clips.forEach((c) => ids.includes(c.id) && (c.muted = on)));
  }

  /** Moves clips to the neighbouring lane, adding a lane below if needed. */
  export function moveLane(ids: number[], by: -1 | 1) {
    if (!doc) return;
    doc.edit("Move to lane", (p) => {
      for (const c of p.clips.filter((k) => ids.includes(k.id))) {
        const li = p.lanes.findIndex((l) => l.id === c.lane) + by;
        if (li < 0) continue;
        if (li >= p.lanes.length) p.lanes.push({ id: p.next_id++, name: String(p.lanes.length + 1), muted: false });
        c.lane = p.lanes[li].id;
      }
    });
  }

  /** Moves a track start, pause start or index to the nearest clip start or end. */
  export function snapMarkerToEdge(track: number, kind: "start" | "pregap" | "index", index = 0) {
    if (!doc) return;
    const t = doc.project.tracks[track];
    const cur = kind === "start" ? t.start : kind === "pregap" ? (t.pregap ?? t.start) : t.indexes[index];
    const edges = doc.project.clips.flatMap((c) => [c.position, c.position + c.length]).map((s) => Math.round(s / SPF));
    if (!edges.length) return;
    const to = edges.reduce((a, b) => (Math.abs(b - cur) < Math.abs(a - cur) ? b : a));
    if (to === cur) return;
    doc.edit("Move marker", (p) => {
      const tr = p.tracks[track];
      if (kind === "start") tr.start = Math.max(1, to);
      else if (kind === "pregap") tr.pregap = Math.min(to, tr.start - 1);
      else tr.indexes[index] = Math.max(tr.start + 1, to);
    });
  }

  function resetGain(ids: number[]) {
    doc?.edit("Reset gain", (p) => p.clips.forEach((c) => ids.includes(c.id) && (c.gain_db = 0)));
  }

  function removeFades(ids: number[]) {
    doc?.edit("Remove fades", (p) => {
      for (const c of p.clips) {
        if (!ids.includes(c.id)) continue;
        c.fade_in.length = 0;
        c.fade_out.length = 0;
      }
    });
  }

  /** Moves the selected clips by a number of CD frames, keeping them on the disc. */
  export function nudge(frames: number) {
    if (!doc || doc.selection.kind !== "clips") return;
    const ids = doc.selection.ids;
    const first = Math.min(...doc.project.clips.filter((c) => ids.includes(c.id)).map((c) => c.position));
    const delta = Math.max(-first, frames * SPF);
    if (!delta) return;
    doc.edit("Nudge clip", (p) => {
      for (const c of p.clips) if (ids.includes(c.id)) c.position += delta;
    });
  }

  let clipboard: Clip[] = [];

  export function copyClips() {
    if (!doc || doc.selection.kind !== "clips") return false;
    const ids = doc.selection.ids;
    clipboard = doc.project.clips.filter((c) => ids.includes(c.id)).map((c) => $state.snapshot(c) as Clip);
    return clipboard.length > 0;
  }

  /** Pastes copied clips at the playhead, keeping their spacing and lanes. */
  export function pasteClips() {
    if (!doc || !clipboard.length) return false;
    const first = Math.min(...clipboard.map((c) => c.position));
    const at = Math.round(doc.playhead / SPF) * SPF;
    const fresh: number[] = [];
    doc.edit("Paste clips", (p) => {
      for (const c of clipboard) {
        if (!p.sources.some((s) => s.id === c.source)) continue;
        const k = structuredClone(c);
        k.id = p.next_id++;
        k.position = at + (c.position - first);
        if (!p.lanes.some((l) => l.id === k.lane)) k.lane = p.lanes[0].id;
        p.clips.push(k);
        fresh.push(k.id);
      }
    });
    doc.selection = { kind: "clips", ids: fresh };
    return fresh.length > 0;
  }

  async function replaceFile(id: number) {
    if (!doc) return;
    const picked = await open({ filters: [{ name: "Audio", extensions: ["wav", "wave", "aif", "aiff", "aifc", "flac", "mp3", "ogg", "oga"] }] });
    if (!picked) return;
    const d = doc;
    try {
      const [p, src] = await api.loadSource(d.snapshot, picked as string);
      const c = p.clips.find((k) => k.id === id)!;
      const s = p.sources.find((k) => k.id === src)!;
      c.source = src;
      c.offset = Math.min(c.offset, Math.max(0, s.length - SPF));
      c.length = Math.max(SPF, Math.min(c.length, s.length - c.offset));
      c.name = (picked as string).split(/[\\/]/).pop()!;
      p.sources = p.sources.filter((k) => p.clips.some((cl) => cl.source === k.id));
      d.replace("Replace audio file", p);
    } catch (e) {
      app.notify("error", `Could not replace the file: ${e}`);
    }
  }

  /** Splits every clip under the given sample positions. */
  export function splitAt(positions: number[]) {
    if (!doc) return;
    const cuts = positions.map((s) => Math.round(s / SPF) * SPF);
    const hit = doc.project.clips.some((c) => cuts.some((s) => s > c.position && s < c.position + c.length));
    if (!hit) return;
    doc.edit("Split", (p) => {
      for (const s of cuts) {
        for (const c of [...p.clips]) {
          if (s <= c.position || s >= c.position + c.length) continue;
          const left = s - c.position;
          const right: Clip = $state.snapshot(c) as Clip;
          right.id = p.next_id++;
          right.position = s;
          right.offset = c.offset + left;
          right.length = c.length - left;
          right.fade_in.length = 0;
          c.length = left;
          c.fade_out.length = 0;
          p.clips.push(right);
        }
      }
    });
  }
</script>

<div
  class="timeline"
  bind:this={host}
  tabindex="-1"
  role="application"
  aria-label="Timeline"
  style:cursor={hover}
>
  <canvas
    bind:this={canvas}
    style:width="{width}px"
    style:height="{height}px"
    onpointerdown={onDown}
    onpointermove={onMove}
    onpointerup={onUp}
    onpointercancel={onUp}
    onwheel={onWheel}
    ondblclick={onDouble}
    oncontextmenu={onContext}
  ></canvas>
  {#if doc}
    {#each doc.project.lanes as lane, i (lane.id)}
      <button
        class="lane-mute"
        class:on={lane.muted}
        style:top="{TOP + i * LANE + 8}px"
        title={lane.muted ? "Unmute lane" : "Mute lane"}
        onclick={() => doc.edit("Mute lane", (p) => (p.lanes[i].muted = !p.lanes[i].muted))}
        oncontextmenu={(e) => laneMenu(e, i)}>M</button
      >
    {/each}
    {#if doc.project.clips.length === 0}
      <div class="empty">
        <p>Drop audio files here or choose <strong>Add audio files</strong> to start a disc.</p>
        <p class="hint">WAV, AIFF, FLAC, MP3 and Ogg at any sample rate. Wyvern converts them to the project rate, and the DDP to 44.1 kHz.</p>
      </div>
    {/if}
  {/if}
  {#if menu}
    <ContextMenu {...menu} onclose={() => (menu = null)} />
  {/if}
</div>

<style>
  .timeline {
    position: relative;
    overflow: hidden;
    height: 100%;
    outline: none;
  }
  canvas {
    display: block;
  }
  .lane-mute {
    position: absolute;
    right: 8px;
    width: 22px;
    min-height: 20px;
    height: 20px;
    padding: 0;
    font-size: 10px;
    font-weight: 600;
    opacity: 0.7;
  }
  .lane-mute.on {
    background: var(--warn);
    color: #11131a;
    opacity: 1;
  }
  .empty {
    position: absolute;
    inset: 50px 0 0 0;
    display: grid;
    place-content: center;
    text-align: center;
    pointer-events: none;
    color: var(--muted);
  }
  .empty p {
    margin: 4px 0;
    font-size: 14px;
  }
  .empty strong {
    color: var(--text);
    font-weight: 600;
  }
  .empty .hint {
    font-size: 12px;
    color: var(--faint);
  }
</style>
