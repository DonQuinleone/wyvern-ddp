<script lang="ts">
  import { app } from "../lib/store.svelte";
  import { SPF } from "../lib/time";
  import { khz } from "../lib/types";
  import Icon from "./Icon.svelte";

  const doc = $derived(app.doc);
  const errors = $derived(doc?.issues.filter((i) => i.severity === "error") ?? []);
  const warnings = $derived(doc?.issues.filter((i) => i.severity === "warning") ?? []);
  let open = $state(false);

  function go(track: number | null, disc: number | null) {
    if (!doc) return;
    if (track == null) doc.selection = { kind: "album", disc: disc ?? 0 };
    else {
      doc.selection = { kind: "track", index: track };
      doc.rows = [track];
      const t = doc.project.tracks[track];
      if (t) app.seek(t.start * SPF);
    }
    open = false;
  }
</script>

<footer>
  <button class="ghost status" class:bad={errors.length} class:warn={!errors.length && warnings.length} onclick={() => (open = !open)} disabled={!doc}>
    {#if !doc?.project.tracks.length}
      <span>Add audio to start</span>
    {:else if errors.length}
      <Icon name="warn" size={13} /> {errors.length} {errors.length === 1 ? "problem stops" : "problems stop"} the DDP export{#if warnings.length}, {warnings.length} {warnings.length === 1 ? "warning" : "warnings"}{/if}
    {:else if warnings.length}
      <Icon name="warn" size={13} /> Ready for DDP, {warnings.length} {warnings.length === 1 ? "warning" : "warnings"}
    {:else}
      <Icon name="check" size={13} /> Ready for DDP
    {/if}
  </button>
  <span class="grow"></span>
  {#if doc?.undoLabel && doc.canUndo}<span class="faint">Undo {doc.undoLabel.toLowerCase()}</span>{/if}
  {#if doc && doc.project.settings.sample_rate !== 44100}
    <span class="faint" title="Playback and exports run at the project rate; the DDP is written at 44.1 kHz, 16-bit">{khz(doc.project.settings.sample_rate)} project, 44.1 kHz DDP</span>
  {:else}
    <span class="faint">44.1 kHz, 16-bit stereo</span>
  {/if}
</footer>

{#if open && doc && doc.issues.length}
  <div class="issues" role="dialog" aria-label="Problems">
    {#each doc.issues as i, k (k)}
      <button class="ghost issue" onclick={() => go(i.track, i.disc)}>
        <span class="lvl {i.severity}">{i.severity === "error" ? "Error" : i.severity === "warning" ? "Warning" : "Note"}</span>
        <span class="where">{doc.issueWhere(i)}</span>
        <span class="msg">{doc.issueText(i)}</span>
      </button>
    {/each}
  </div>
{/if}

<style>
  footer {
    display: flex;
    align-items: center;
    gap: 14px;
    height: 28px;
    padding: 0 8px;
    background: var(--panel);
    border-top: 1px solid var(--line);
    font-size: 12px;
  }
  .status {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-height: 22px;
    padding: 0 8px;
    color: var(--ok);
  }
  .status.bad {
    color: var(--error);
  }
  .status.warn {
    color: var(--warn);
  }
  .grow {
    flex: 1;
  }
  .faint {
    color: var(--faint);
  }
  .issues {
    position: fixed;
    left: 8px;
    bottom: 34px;
    z-index: 40;
    width: 560px;
    max-height: 320px;
    overflow: auto;
    padding: 6px;
    background: var(--raised);
    border: 1px solid var(--line-strong);
    border-radius: 8px;
    box-shadow: var(--shadow);
  }
  .issue {
    display: grid;
    grid-template-columns: 64px 64px 1fr;
    gap: 8px;
    width: 100%;
    text-align: left;
    align-items: baseline;
  }
  .lvl {
    font-size: 11px;
    font-weight: 600;
  }
  .lvl.error {
    color: var(--error);
  }
  .lvl.warning {
    color: var(--warn);
  }
  .where {
    color: var(--muted);
  }
</style>
