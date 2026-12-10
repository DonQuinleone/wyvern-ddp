<script lang="ts">
  import { api } from "../lib/api";
  import { app, discAlbum } from "../lib/store.svelte";
  import { deleteTracks } from "../lib/tracks";
  import { msf, parseMsf, SPF } from "../lib/time";
  import { trackColor } from "../lib/colors";
  import type { TextKey } from "../lib/types";
  import ContextMenu, { type MenuItem } from "./ContextMenu.svelte";

  let { onaddindex }: { onaddindex: (frame: number) => void } = $props();

  const doc = $derived(app.doc);
  const cols = $derived(doc ? doc.columnOrder.filter((c) => doc.columns[c.key]) : []);
  const discs = $derived(doc ? Array.from({ length: doc.discCount }, (_, k) => k) : []);
  let menu = $state<{ x: number; y: number; items: MenuItem[] } | null>(null);
  const TEXT: TextKey[] = ["title", "performer", "songwriter", "composer", "arranger", "message"];
  let wrap = $state<HTMLDivElement>();
  const HELP: Record<string, string> = {
    start: "Where the track begins (index 01) on its CD, in minutes:seconds:frames. 75 frames make a second.",
    pregap:
      "The pause (pregap, index 00) played before the track starts. Type a time here, drag the dashed marker before the track's flag on the timeline, or use the track's right-click menu.",
    isrc: "International Standard Recording Code for the track, from your label or national ISRC agency.",
    flags:
      "Copy: the disc tells players digital copying is permitted (the DCP flag). Emph: the audio was mastered with 50/15 µs pre-emphasis; leave off unless you know it was.",
  };

  // Keep the selected track's row in view when the selection comes from the timeline or transport.
  $effect(() => {
    const sel = doc?.selection;
    if (sel?.kind !== "track") return;
    wrap?.querySelector(`[data-row="${sel.index}"]`)?.scrollIntoView({ block: "nearest" });
  });

  /** Track 1 always starts its pause at 00:00:00, marked or not. */
  function pauseOf(i: number) {
    const t = doc!.project.tracks[i];
    return t.start - (t.pregap ?? (i === 0 ? 0 : t.start));
  }

  function issuesFor(i: number | null) {
    return doc?.issues.filter((x) => x.track === i) ?? [];
  }

  /** An issue with one of the codes on track i, or on CD k's album row when i is null. */
  function issueFor(i: number | null, codes: string[], k = 0) {
    return doc?.issues.find((x) => x.track === i && (i != null || (x.disc ?? 0) === k) && codes.includes(x.code));
  }

  /** Text the CD-Text character set cannot hold, in one field. */
  function charsetIssue(i: number | null, key: string, k = 0) {
    return doc?.issues.find((x) => x.code === "cdtext-charset" && x.field === key && x.track === i && (i != null || (x.disc ?? 0) === k));
  }

  /** Timeline frame of 00:00:00 on the CD that holds track i: times in the table are CD times. */
  const origin = (i: number) => doc!.discStart(doc!.discOf(i));

  function commitText(i: number | null, key: TextKey, value: string, k = 0) {
    if (!doc) return;
    const cur = i == null ? discAlbum(doc.project, k).text[key] : doc.project.tracks[i].text[key];
    if (cur === value) return;
    doc.edit(`Edit ${key}`, (p) => {
      if (i == null) discAlbum(p, k).text[key] = value;
      else p.tracks[i].text[key] = value;
    });
  }

  async function commitIsrc(i: number, value: string, input: HTMLInputElement) {
    if (!doc) return;
    let v = value.trim();
    if (v) {
      try {
        v = await api.checkIsrc(v);
        input.classList.remove("invalid");
      } catch (e) {
        input.classList.add("invalid");
        input.title = String(e);
        app.notify("error", `Track ${i + 1}: ${e}`);
        return;
      }
    }
    if (doc.project.tracks[i].isrc === v) {
      input.value = v;
      return;
    }
    doc.edit("Edit ISRC", (p) => (p.tracks[i].isrc = v));
  }

  async function commitUpc(value: string, input: HTMLInputElement, k: number) {
    if (!doc) return;
    let v = value.trim();
    if (v) {
      try {
        v = await api.checkUpc(v);
        input.classList.remove("invalid");
      } catch (e) {
        input.classList.add("invalid");
        app.notify("error", `UPC/EAN: ${e}`);
        return;
      }
    }
    if (discAlbum(doc.project, k).upc !== v) doc.edit("Edit UPC/EAN", (p) => (discAlbum(p, k).upc = v));
    input.value = v;
  }

  function commitStart(i: number, text: string, input: HTMLInputElement) {
    if (!doc) return;
    const o = origin(i);
    const parsed = parseMsf(text);
    const f = parsed == null ? null : parsed + o;
    const t = doc.project.tracks[i];
    if (f == null) {
      input.value = msf(t.start - o);
      return;
    }
    const prevEnd = i > 0 ? Math.max(doc.project.tracks[i - 1].start, ...doc.project.tracks[i - 1].indexes) + 1 : 0;
    const pause = t.pregap != null ? t.start - t.pregap : 0;
    const limit = t.indexes[0] ?? doc.trackEnd(i);
    const nf = Math.max(prevEnd + (i > 0 ? pause : 0), Math.min(limit - 1, f));
    if (nf !== f) app.notify("info", `Track ${doc.trackNo(i)} start kept between its neighbours at ${msf(nf - o)}.`);
    input.value = msf(nf - o);
    if (nf === t.start) return;
    doc.edit("Move track", (p) => {
      p.tracks[i].start = nf;
      if (i > 0 && t.pregap != null) p.tracks[i].pregap = nf - pause;
    });
  }

  /** Moves the end of CD k: the lead-out of the last CD, or the start of the next CD's pause. */
  function commitEnd(k: number, text: string, input: HTMLInputElement) {
    if (!doc) return;
    const o = doc.discStart(k);
    const cur = doc.discEnd(k);
    const parsed = parseMsf(text);
    if (parsed == null) {
      input.value = msf(cur - o);
      return;
    }
    const f = parsed + o;
    const last = doc.discTracks(k)[1];
    const lt = doc.project.tracks[last - 1];
    const next = doc.project.tracks[last];
    const lo = Math.max(lt.start, ...lt.indexes) + 1;
    // The next CD keeps the 2-second pause its first track needs.
    const hi = next ? Math.max(lo, next.start - 150) : Infinity;
    const nf = Math.max(lo, Math.min(hi, f));
    if (nf !== f) app.notify("info", `The end of the CD was kept ${nf === lo ? "after its last marker" : "2 seconds before the next CD's first track"}, at ${msf(nf - o)}.`);
    input.value = msf(nf - o);
    if (nf === cur) return;
    doc.edit("Move end", (p) => {
      if (next) p.tracks[last].pregap = nf;
      else p.end = nf;
    });
  }

  function commitPause(i: number, text: string, input: HTMLInputElement) {
    if (!doc) return;
    const t = doc.project.tracks[i];
    const f = parseMsf(text);
    const cur = pauseOf(i);
    if (f == null) {
      input.value = msf(cur);
      return;
    }
    if (f !== cur) doc.setPause(i, f);
  }

  function commitIndex(i: number, k: number, text: string, input: HTMLInputElement) {
    if (!doc) return;
    const t = doc.project.tracks[i];
    const o = origin(i);
    const parsed = parseMsf(text);
    const f = parsed == null ? null : parsed + o;
    const lo = k > 0 ? t.indexes[k - 1] + 1 : t.start + 1;
    const hi = k + 1 < t.indexes.length ? t.indexes[k + 1] - 1 : doc.trackEnd(i) - 1;
    if (f == null || f < lo || f > hi) {
      input.value = msf(t.indexes[k] - o);
      if (f != null) app.notify("error", `Index must stay between ${msf(lo - o)} and ${msf(hi - o)}.`);
      return;
    }
    if (f !== t.indexes[k]) doc.edit("Move index", (p) => (p.tracks[i].indexes[k] = f));
  }

  function key(e: KeyboardEvent, revert: string) {
    const el = e.currentTarget as HTMLInputElement;
    if (e.key === "Enter") {
      el.blur();
    } else if (e.key === "Escape") {
      el.value = revert;
      el.blur();
    } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      // Move to the same column in the next or previous row, like a spreadsheet.
      const cell = el.closest("td")!;
      const col = [...cell.parentElement!.children].indexOf(cell);
      let row = cell.parentElement as HTMLElement | null;
      do row = (e.key === "ArrowDown" ? row?.nextElementSibling : row?.previousElementSibling) as HTMLElement | null;
      while (row && !["track", "album", "end"].some((c) => row!.classList.contains(c)));
      const next = row?.children[col]?.querySelector("input");
      if (next) {
        e.preventDefault();
        el.blur();
        (next as HTMLInputElement).focus();
        (next as HTMLInputElement).select();
      }
    }
  }

  function selectRow(i: number, e: MouseEvent) {
    if (!doc) return;
    if (e.shiftKey && doc.rows.length) {
      const a = Math.min(doc.rows[0], i);
      const b = Math.max(doc.rows[0], i);
      doc.rows = Array.from({ length: b - a + 1 }, (_, k) => a + k);
    } else if (e.metaKey) {
      doc.rows = doc.rows.includes(i) ? doc.rows.filter((r) => r !== i) : [...doc.rows, i];
    } else {
      doc.rows = [i];
    }
    doc.selection = { kind: "track", index: i };
    const t = doc.project.tracks[i];
    const s = (t.pregap ?? t.start) * SPF;
    if (s < doc.view.start || s > doc.view.start + doc.view.spp * 800) doc.view.start = Math.max(0, s - doc.view.spp * 80);
    app.seek(t.start * SPF);
  }

  async function fillIsrcDown(from: number) {
    if (!doc) return;
    const base = doc.project.tracks[from].isrc;
    if (!base) {
      app.notify("error", "Enter an ISRC in this row first.");
      return;
    }
    const values: string[] = [];
    for (let k = 1; from + k < doc.project.tracks.length; k++) {
      const v = await api.nextIsrc(base, k);
      if (!v) {
        app.notify("error", "The ISRC designation code would run past 99999.");
        return;
      }
      values.push(v);
    }
    doc.edit("Fill ISRCs", (p) => values.forEach((v, k) => (p.tracks[from + 1 + k].isrc = v)));
  }

  function copyDown(from: number, k: TextKey) {
    if (!doc) return;
    const v = doc.project.tracks[from].text[k];
    doc.edit(`Copy ${k} down`, (p) => p.tracks.slice(from + 1).forEach((t) => (t.text[k] = v)));
  }

  function rowMenu(e: MouseEvent, i: number, col?: string) {
    if (!doc) return;
    e.preventDefault();
    if (!doc.rows.includes(i)) doc.rows = [i];
    const d = doc;
    const rows = d.rows;
    const t = d.project.tracks[i];
    const k = d.discOf(i);
    const items: MenuItem[] = [
      { label: `Play track ${d.trackNo(i)}`, action: () => app.play(t.start * SPF) },
      { label: "Preview transition", disabled: i === 0, action: () => app.previewTransition(i) },
      {
        label: rows.length > 1 ? `Export ${rows.length} tracks…` : "Export this track…",
        action: () => {
          app.exportOnly = [...rows].sort((a, b) => a - b);
          app.dialog = "export-tracks";
        },
      },
      { sep: true },
    ];
    if (col === "isrc") items.push({ label: "Fill ISRCs down, counting up", action: () => fillIsrcDown(i) });
    if (col && TEXT.includes(col as TextKey)) {
      items.push({ label: `Copy ${col} to the tracks below`, action: () => copyDown(i, col as TextKey) });
    }
    items.push(
      { label: "Shift CD-Text and ISRC up", disabled: rows.some((r) => r === 0), action: () => d.shiftText(rows, -1, TEXT) },
      { label: "Shift CD-Text and ISRC down", disabled: rows.some((r) => r === d.project.tracks.length - 1), action: () => d.shiftText(rows, 1, TEXT) },
      { sep: true },
      { label: "Add index at playhead", action: () => onaddindex(Math.round(d.playhead / SPF)) },
      { label: "Copy permitted", action: () => d.edit("Copy flag", (p) => rows.forEach((r) => (p.tracks[r].copy_permitted = !t.copy_permitted))) },
      { label: "Pre-emphasis", action: () => d.edit("Emphasis flag", (p) => rows.forEach((r) => (p.tracks[r].pre_emphasis = !t.pre_emphasis))) },
      { sep: true },
      { label: "Start a new CD here", disabled: d.isDiscFirst(i), action: () => d.startDisc(i) },
      { label: "Join with the previous CD", disabled: k === 0, action: () => d.joinDisc(k) },
      { label: "Join with the next CD", disabled: k + 1 >= d.discCount, action: () => d.joinDisc(k + 1) },
      { sep: true },
      {
        label: rows.length > 1 ? `Delete ${rows.length} track markers` : "Delete track marker",
        disabled: rows.some((r) => d.isDiscFirst(r)),
        action: () =>
          d.edit("Delete track", (p) => {
            deleteTracks(p, rows);
            d.rows = [];
          }),
      },
    );
    menu = { x: e.clientX, y: e.clientY, items };
  }

  /** A cell's value as text, as the table shows it. */
  function cellText(i: number, key: string): string {
    const t = doc!.project.tracks[i];
    switch (key) {
      case "start":
        return msf(t.start - origin(i));
      case "pregap":
        return msf(pauseOf(i));
      case "length":
        return msf(doc!.trackEnd(i) - t.start);
      case "isrc":
        return t.isrc;
      case "flags":
        return [t.copy_permitted && "Copy", t.pre_emphasis && "Emph"].filter(Boolean).join(", ");
      default:
        return t.text[key as TextKey] ?? "";
    }
  }

  /** Copies a column with the track numbers as tab-separated lines, ready to paste into a spreadsheet. */
  async function copyColumn(key: string, label: string) {
    if (!doc) return;
    const d = doc;
    const multi = d.discCount > 1;
    const clean = (v: string) => v.replace(/[\t\r\n]+/g, " ");
    const lines = [[...(multi ? ["CD"] : []), "#", label].join("\t")];
    d.project.tracks.forEach((_, i) => lines.push([...(multi ? [d.discOf(i) + 1] : []), d.trackNo(i), clean(cellText(i, key))].join("\t")));
    const text = lines.join("\n");
    try {
      await navigator.clipboard.writeText(text);
    } catch {
      const area = document.createElement("textarea");
      area.value = text;
      document.body.append(area);
      area.select();
      document.execCommand("copy");
      area.remove();
    }
    app.notify("ok", `Copied the ${label} column.`);
  }

  function headerMenu(e: MouseEvent) {
    e.preventDefault();
    const key = (e.target as HTMLElement).closest("th")?.className.split(" ")[0];
    const col = doc!.columnOrder.find((c) => c.key === key);
    menu = {
      x: e.clientX,
      y: e.clientY,
      items: [
        ...(col ? [{ label: "Copy column", disabled: !doc!.project.tracks.length, action: () => copyColumn(col.key, col.label) }, { sep: true as const }] : []),
        ...doc!.columnOrder.map((c) => ({
          label: `${doc!.columns[c.key] ? "✓ " : "   "}${c.label}`,
          disabled: c.key === "title",
          action: () => {
            const on = !doc!.columns[c.key];
            doc!.edit(on ? "Show column" : "Hide column", (p) => (p.settings.columns[c.key] = on));
          },
        })),
      ],
    };
  }
</script>

{#if doc}
  <div class="wrap" bind:this={wrap}>
    <table>
      <thead>
        <tr oncontextmenu={headerMenu}>
          <th class="num">#</th>
          {#each cols as c (c.key)}
            <th class={c.key} title={HELP[c.key] ?? ""}>{c.label}</th>
          {/each}
        </tr>
      </thead>
      <tbody>
        {#each discs as k (k)}
          {@const [first, last] = doc.discTracks(k)}
          {@const album = discAlbum(doc.project, k)}
          {#if discs.length > 1}
            <tr class="discrow">
              <td colspan={cols.length + 1}>
                <strong>CD {k + 1}</strong>
                <span class="sub">{last - first} {last - first === 1 ? "track" : "tracks"}, {msf(doc.discEnd(k) - doc.discStart(k))}</span>
              </td>
            </tr>
          {/if}
          <tr class="album" class:sel={doc.selection.kind === "album" && (doc.selection.disc ?? 0) === k}>
            <td class="num">
              <button class="chip disc" onclick={() => (doc.selection = { kind: "album", disc: k })} title={discs.length > 1 ? `Details of CD ${k + 1}` : "Disc details"}>CD</button>
            </td>
            {#each cols as c (c.key)}
              {@const bad = charsetIssue(null, c.key, k)}
              <td class={c.key}>
                {#if TEXT.includes(c.key as TextKey)}
                  <input
                    value={album.text[c.key as TextKey]}
                    placeholder={c.key === "title" ? "Album title" : c.key === "performer" ? "Album artist" : ""}
                    class:soft={c.key === "title" && !!issueFor(null, ["cdtext-album-title"], k)}
                    class:invalid={!!bad}
                    title={bad?.message ?? ""}
                    onblur={(e) => commitText(null, c.key as TextKey, e.currentTarget.value, k)}
                    onkeydown={(e) => key(e, album.text[c.key as TextKey])}
                    spellcheck="false"
                  />
                {:else if c.key === "isrc"}
                  <input
                    class="mono"
                    value={album.upc}
                    placeholder="UPC/EAN"
                    onblur={(e) => commitUpc(e.currentTarget.value, e.currentTarget, k)}
                    onkeydown={(e) => key(e, album.upc)}
                    spellcheck="false"
                  />
                {:else if c.key === "length"}
                  <span class="mono ro">{msf(Math.max(0, doc.discEnd(k) - (doc.project.tracks[first]?.start ?? 0)))}</span>
                {/if}
              </td>
            {/each}
          </tr>
          {#each doc.project.tracks.slice(first, last) as t, j (t.id)}
            {@const i = first + j}
            {@const o = origin(i)}
            {@const issues = issuesFor(i)}
            {@const marked = issues.filter((x) => x.severity !== "info")}
            <tr
              class="track"
              class:sel={doc.rows.includes(i)}
              data-row={i}
              class:playing={app.playing && doc.trackAt(Math.floor(doc.playhead / SPF)) === i}
              oncontextmenu={(e) => rowMenu(e, i, (e.target as HTMLElement).closest("td")?.className.split(" ")[0])}
            >
              <td class="num">
                <button
                  class="chip"
                  style:background={trackColor(i)}
                  onclick={(e) => selectRow(i, e)}
                  title={issues.map((x) => doc.issueText(x)).join("\n") || `Track ${j + 1}`}
                >
                  {j + 1}
                  {#if marked.length}<span class="dot" class:err={marked.some((x) => x.severity === "error")}></span>{/if}
                </button>
              </td>
              {#each cols as c (c.key)}
                {@const bad = charsetIssue(i, c.key)}
                <td class={c.key}>
                  {#if TEXT.includes(c.key as TextKey)}
                    <input
                      value={t.text[c.key as TextKey]}
                      placeholder={c.key === "title" ? `Track ${j + 1}` : ""}
                      class:soft={c.key === "title" && !!issueFor(i, ["cdtext-track-title"])}
                      class:invalid={!!bad}
                      title={bad?.message ?? ""}
                      onblur={(e) => commitText(i, c.key as TextKey, e.currentTarget.value)}
                      onkeydown={(e) => key(e, t.text[c.key as TextKey])}
                      spellcheck="false"
                    />
                  {:else if c.key === "start"}
                    <input
                      class="mono"
                      value={msf(t.start - o)}
                      class:invalid={!!issueFor(i, ["track-order", "first-pregap"])}
                      onblur={(e) => commitStart(i, e.currentTarget.value, e.currentTarget)}
                      onkeydown={(e) => key(e, msf(t.start - o))}
                    />
                  {:else if c.key === "pregap"}
                    <input
                      class="mono"
                      value={msf(pauseOf(i))}
                      class:invalid={!!issueFor(i, ["first-pregap", "pregap-order"])}
                      onblur={(e) => commitPause(i, e.currentTarget.value, e.currentTarget)}
                      onkeydown={(e) => key(e, msf(pauseOf(i)))}
                    />
                  {:else if c.key === "length"}
                    <span class="mono ro" class:bad={!!issueFor(i, ["track-too-short"])}>{msf(doc.trackEnd(i) - t.start)}</span>
                  {:else if c.key === "isrc"}
                    <input
                      class="mono"
                      value={t.isrc}
                      placeholder="CC-XXX-YY-NNNNN"
                      class:invalid={!!issueFor(i, ["isrc", "isrc-duplicate"])}
                      title={issueFor(i, ["isrc", "isrc-duplicate"])?.message ?? ""}
                      onblur={(e) => commitIsrc(i, e.currentTarget.value, e.currentTarget)}
                      onkeydown={(e) => key(e, t.isrc)}
                      spellcheck="false"
                    />
                  {:else if c.key === "flags"}
                    <span class="flags">
                      <button
                        class="flag"
                        class:on={t.copy_permitted}
                        title="Digital copy permitted (DCP flag)"
                        onclick={() => doc.edit("Copy flag", (p) => (p.tracks[i].copy_permitted = !t.copy_permitted))}>Copy</button
                      >
                      <button
                        class="flag"
                        class:on={t.pre_emphasis}
                        title="Pre-emphasis (50/15 µs). Leave off unless the audio was mastered with emphasis."
                        onclick={() => doc.edit("Emphasis flag", (p) => (p.tracks[i].pre_emphasis = !t.pre_emphasis))}>Emph</button
                      >
                      {#if t.hidden_audio && doc.isDiscFirst(i)}
                        <button class="flag on" title="Hidden audio before index 01. Change it in the track inspector." onclick={(e) => selectRow(i, e)}>Hidden</button>
                      {/if}
                    </span>
                  {/if}
                </td>
              {/each}
            </tr>
            {#each t.indexes as ix, n (n)}
              <tr class="index">
                <td class="num"><span class="sub mono">{String(n + 2).padStart(2, "0")}</span></td>
                {#each cols as c (c.key)}
                  <td class={c.key}>
                    {#if c.key === "start"}
                      <input
                        class="mono"
                        value={msf(ix - o)}
                        onblur={(e) => commitIndex(i, n, e.currentTarget.value, e.currentTarget)}
                        onkeydown={(e) => key(e, msf(ix - o))}
                      />
                    {:else if c.key === "title"}
                      <span class="ro sublabel">
                        Index {n + 2}
                        <button class="ghost x" title="Delete index" onclick={() => doc.edit("Delete index", (p) => p.tracks[i].indexes.splice(n, 1))}>×</button>
                      </span>
                    {/if}
                  </td>
                {/each}
              </tr>
            {/each}
          {/each}
          {#if last > first}
            {@const end = msf(doc.discEnd(k) - doc.discStart(k))}
            <tr class="end">
              <td class="num"><span class="sub">End</span></td>
              {#each cols as c (c.key)}
                <td class={c.key}>
                  {#if c.key === "start" || (c.key === "title" && !doc.columns.start)}
                    <input
                      class="mono"
                      value={end}
                      title="Where the CD ends (its lead-out), in minutes:seconds:frames"
                      onblur={(e) => commitEnd(k, e.currentTarget.value, e.currentTarget)}
                      onkeydown={(e) => key(e, end)}
                    />
                  {:else if c.key === "title"}
                    <span class="ro sublabel">{discs.length > 1 ? `End of CD ${k + 1}` : "End of the disc"}</span>
                  {/if}
                </td>
              {/each}
            </tr>
          {/if}
        {/each}
      </tbody>
    </table>
    {#if doc.project.tracks.length === 0}
      <p class="none">No tracks yet. Tracks appear when you add audio, or double-click the marker strip above the waveform to place one.</p>
    {/if}
  </div>
  {#if menu}
    <ContextMenu {...menu} onclose={() => (menu = null)} />
  {/if}
{/if}

<style>
  .wrap {
    height: 100%;
    overflow: auto;
  }
  table {
    border-collapse: separate;
    border-spacing: 0;
    width: 100%;
    min-width: 760px;
  }
  thead th {
    position: sticky;
    top: 0;
    z-index: 1;
    background: var(--panel);
    color: var(--muted);
    font-weight: 500;
    font-size: 12px;
    text-align: left;
    padding: 6px 8px;
    border-bottom: 1px solid var(--line);
    white-space: nowrap;
  }
  td {
    padding: 1px 2px;
    border-bottom: 1px solid color-mix(in srgb, var(--line) 55%, transparent);
    height: 30px;
  }
  td input {
    width: 100%;
    background: transparent;
    border-color: transparent;
    padding: 3px 6px;
  }
  td input::placeholder {
    opacity: 0;
  }
  tr.album td input::placeholder,
  td input:focus::placeholder {
    opacity: 1;
  }
  td input:hover {
    border-color: var(--line);
  }
  td input:focus {
    background: var(--sunken);
    border-color: var(--accent);
  }
  td input.soft {
    border-color: color-mix(in srgb, var(--warn) 60%, transparent);
  }
  td input.invalid {
    border-color: var(--error);
    background: color-mix(in srgb, var(--error) 10%, transparent);
  }
  .num {
    width: 46px;
    text-align: center;
  }
  .title {
    min-width: 200px;
  }
  .performer {
    min-width: 150px;
  }
  .start,
  .pregap,
  .length {
    width: 96px;
  }
  .isrc {
    width: 150px;
  }
  .flags {
    width: 104px;
  }
  .ro {
    display: block;
    padding: 0 7px;
    color: var(--muted);
  }
  .ro.bad {
    color: var(--error);
  }
  .chip {
    position: relative;
    width: 32px;
    min-height: 22px;
    height: 22px;
    padding: 0;
    border: 0;
    border-radius: 11px;
    font-weight: 600;
    font-size: 12px;
    color: #11131a;
  }
  .chip.disc {
    background: var(--raised);
    color: var(--muted);
    border: 1px solid var(--line-strong);
    font-size: 10px;
  }
  .dot {
    position: absolute;
    top: -2px;
    right: -3px;
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: var(--warn);
    border: 2px solid var(--bg);
  }
  .dot.err {
    background: var(--error);
  }
  tr.sel td {
    background: var(--accent-soft);
  }
  tr.playing td:first-child {
    box-shadow: inset 3px 0 0 var(--playhead);
  }
  tr.album td {
    background: color-mix(in srgb, var(--panel) 70%, transparent);
    border-bottom: 1px solid var(--line);
  }
  tr.index td,
  tr.end td {
    height: 26px;
  }
  tr.discrow td {
    padding: 10px 10px 4px;
    border-bottom: 1px solid var(--line);
  }
  tr.discrow .sub {
    margin-left: 8px;
  }
  .sub {
    color: var(--faint);
    font-size: 11px;
  }
  .sublabel {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
  }
  .x {
    min-height: 0;
    padding: 0 6px;
  }
  .flags {
    display: flex;
    gap: 4px;
    padding-left: 6px;
  }
  .flag {
    min-height: 20px;
    height: 20px;
    padding: 0 6px;
    font-size: 11px;
    color: var(--faint);
  }
  .none {
    color: var(--muted);
    padding: 12px 16px;
    margin: 0;
  }
</style>
