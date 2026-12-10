<script lang="ts">
  import { revealItemInDir } from "@tauri-apps/plugin-opener";
  import type { Verification } from "../lib/types";
  import { msf } from "../lib/time";
  import Dialog from "./Dialog.svelte";
  import Icon from "./Icon.svelte";

  let {
    title,
    result,
    dir,
    onclose,
    onopen,
  }: { title: string; result: Verification; dir: string; onclose: () => void; onopen?: () => void } = $props();
  const p = $derived(result.project);
  const errors = $derived(result.findings.filter((f) => f.level === "error").length);
  const warnings = $derived(result.findings.filter((f) => f.level === "warning").length);
</script>

<Dialog {title} wide {onclose}>
  <div class="verdict" class:bad={!result.ok}>
    <Icon name={result.ok ? "check" : "warn"} size={22} />
    <div>
      <strong>{result.ok ? "The image is valid and every checksum matches." : "The image has problems."}</strong>
      <span>{errors} {errors === 1 ? "error" : "errors"}, {warnings} {warnings === 1 ? "warning" : "warnings"}. {dir}</span>
    </div>
  </div>
  <ul class="findings">
    {#each result.findings as f, i (i)}
      <li class={f.level}><span class="lvl">{f.level === "ok" ? "OK" : f.level === "warning" ? "Warning" : "Error"}</span>{f.message}</li>
    {/each}
  </ul>
  {#if p}
    <h4>Read back from the image</h4>
    <p class="album">{p.album.text.title || "No album title"}{p.album.text.performer ? `, ${p.album.text.performer}` : ""}{p.album.upc ? `. UPC/EAN ${p.album.upc}` : ""}</p>
    <table>
      <thead><tr><th>#</th><th>Start</th><th>Pause</th><th>Indexes</th><th>ISRC</th><th>Title</th><th>Performer</th></tr></thead>
      <tbody>
        {#each p.tracks as t, i (i)}
          <tr>
            <td>{i + 1}</td>
            <td class="mono">{msf(t.start)}</td>
            <td class="mono">{msf(t.start - (t.pregap ?? (i === 0 ? 0 : t.start)))}</td>
            <td class="mono">{t.indexes.length ? t.indexes.map(msf).join(", ") : ""}</td>
            <td class="mono">{t.isrc}</td>
            <td>{t.text.title}</td>
            <td>{t.text.performer}</td>
          </tr>
        {/each}
        <tr><td>End</td><td class="mono">{msf(p.end)}</td><td colspan="5"></td></tr>
      </tbody>
    </table>
  {/if}
  {#snippet footer()}
    <button onclick={() => revealItemInDir(dir)}>Show in Finder</button>
    {#if onopen}
      <button class="ghost" onclick={onclose}>Cancel</button>
      <button class="primary" onclick={onopen}>Open anyway</button>
    {:else}
      <button class="primary" onclick={onclose}>Done</button>
    {/if}
  {/snippet}
</Dialog>

<style>
  .verdict {
    display: flex;
    gap: 12px;
    align-items: center;
    padding: 12px 14px;
    border-radius: 8px;
    background: color-mix(in srgb, var(--ok) 12%, transparent);
    color: var(--ok);
  }
  .verdict.bad {
    background: color-mix(in srgb, var(--error) 12%, transparent);
    color: var(--error);
  }
  .verdict div {
    display: flex;
    flex-direction: column;
  }
  .verdict span {
    color: var(--muted);
    font-size: 12px;
    word-break: break-all;
  }
  .findings {
    list-style: none;
    padding: 0;
    margin: 12px 0;
    max-height: 200px;
    overflow: auto;
    font-size: 12px;
  }
  .findings li {
    display: flex;
    gap: 10px;
    padding: 3px 0;
    border-bottom: 1px solid var(--line);
  }
  .lvl {
    width: 56px;
    flex: none;
    font-weight: 600;
    color: var(--ok);
  }
  .warning .lvl {
    color: var(--warn);
  }
  .error .lvl {
    color: var(--error);
  }
  h4 {
    margin: 12px 0 4px;
  }
  .album {
    margin: 0 0 8px;
    color: var(--muted);
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 12px;
  }
  th {
    text-align: left;
    color: var(--muted);
    font-weight: 500;
    border-bottom: 1px solid var(--line);
    padding: 4px;
  }
  td {
    padding: 3px 4px;
    border-bottom: 1px solid var(--line);
  }
</style>
