<script lang="ts">
  import { app, discAlbum } from "../lib/store.svelte";
  import { emptyTags, TAG_FIELDS, type FileTags } from "../lib/types";

  /** File tags of track `track`, or of CD `disc` when no track is given. */
  let { track = null, disc = 0 }: { track?: number | null; disc?: number } = $props();
  const doc = $derived(app.doc);
  const own = $derived(doc ? (track == null ? discAlbum(doc.project, disc).tags : doc.project.tracks[track]?.tags) : undefined);
  const album = $derived(doc && track != null ? discAlbum(doc.project, doc.discOf(track)).tags : undefined);
  const filled = $derived(TAG_FIELDS.filter((f) => own?.[f.key]?.trim()).length);

  function edit(key: keyof FileTags, label: string, value: string) {
    if (!doc || (own?.[key] ?? "") === value) return;
    const [t, k] = [track, disc];
    doc.edit(label, (p) => {
      const target = t == null ? discAlbum(p, k) : p.tracks[t];
      target.tags = { ...emptyTags(), ...target.tags, [key]: value };
    });
  }
</script>

<details>
  <summary>File tags{#if filled}<span class="count">{filled}</span>{/if}</summary>
  <p class="hint">
    Written into exported files only, never onto the disc. {track == null ? "Tracks take these unless they set their own." : "Empty fields take the album's value, shown in grey."}
  </p>
  <div class="grid">
    {#each TAG_FIELDS as f (f.key)}
      <label class:wide={f.key === "lyrics"}>
        {f.label}
        {#if f.key === "lyrics"}
          <textarea rows="4" value={own?.lyrics ?? ""} placeholder={album?.lyrics ?? ""} onblur={(e) => edit("lyrics", "Lyrics", e.currentTarget.value)}></textarea>
        {:else}
          <input value={own?.[f.key] ?? ""} placeholder={album?.[f.key] || f.placeholder || ""} onblur={(e) => edit(f.key, f.label, e.currentTarget.value)} />
        {/if}
      </label>
    {/each}
  </div>
</details>

<style>
  summary {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 6px 0 2px;
    font-size: 12px;
    font-weight: 600;
    color: var(--muted);
    cursor: pointer;
  }
  .count {
    padding: 0 6px;
    border-radius: 8px;
    background: var(--accent-soft);
    color: var(--accent);
    font-weight: 500;
  }
  .hint {
    color: var(--faint);
    font-size: 12px;
    margin: 4px 0 8px;
  }
  .grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 3px;
    font-size: 12px;
    min-width: 0;
  }
  label.wide {
    grid-column: 1 / -1;
  }
  input,
  textarea {
    color: var(--text);
    font-size: 13px;
    min-width: 0;
  }
  textarea {
    resize: vertical;
    font-family: inherit;
  }
</style>
