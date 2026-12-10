<script lang="ts">
  import { app, KEY_ACTIONS, keyName } from "../lib/store.svelte";
  import Dialog from "./Dialog.svelte";

  const FIXED: Record<string, [string, string][]> = {
    Editing: [["Shift + Delete", "Delete only the selected clips"], ["Alt + Delete", "Delete the selected clips and close the gap"], ["Shift + nudge", "Nudge by one second"], ["⌘C / ⌘V", "Copy selected clips, paste at the playhead"], ["⌘Z / ⇧⌘Z", "Undo or redo"], ["⌘A", "Select every clip"]],
    Timeline: [["⌘0", "Zoom to fit"], ["⌘ + scroll", "Zoom around the pointer"], ["Shift + scroll", "Scroll sideways"], ["Alt + scroll", "Waveform height"], ["Drag on the ruler", "Set the cycle range"], ["Alt + drag a track marker", "Move it without its pause"], ["Drag a clip's gain line", "Change its gain; Shift for 0.1 dB steps"], ["Double-click the marker strip", "Add a track"]],
    Projects: [["⌘N / ⌘O / ⌘S", "New, open or save"], ["⌘I", "Add audio files"], ["⇧⌘D", "Write a DDP image"], ["⇧⌘E", "Export tracks"], ["⌘,", "Settings"]],
  };

  const GROUPS = $derived(
    ["Playback", "Editing", "Timeline", "Projects"].map((g): [string, [string, string][]] => [
      g,
      [
        ...KEY_ACTIONS.filter((a) => a.group === g && app.settings.keys[a.id]).map((a): [string, string] => [keyName(app.settings.keys[a.id]), a.label]),
        ...(FIXED[g] ?? []),
      ],
    ]),
  );
</script>

<Dialog title="Keyboard shortcuts" wide onclose={() => (app.dialog = null)}>
  <p class="note">Single-key shortcuts are ignored while you are typing in a field. Change them in Settings, Shortcuts.</p>
  <div class="cols">
    {#each GROUPS as [g, rows] (g)}
      <section>
        <h4>{g}</h4>
        <dl>
          {#each rows as [k, d] (d)}<dt><kbd>{k}</kbd></dt><dd>{d}</dd>{/each}
        </dl>
      </section>
    {/each}
  </div>
  {#snippet footer()}<button class="primary" onclick={() => (app.dialog = null)}>Done</button>{/snippet}
</Dialog>

<style>
  .note {
    color: var(--muted);
    margin: 0 0 12px;
  }
  .cols {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 16px 28px;
  }
  h4 {
    margin: 0 0 6px;
    font-size: 13px;
  }
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 5px 12px;
    margin: 0;
    font-size: 12px;
  }
  dd {
    margin: 0;
    color: var(--muted);
  }
  kbd {
    font-family: var(--mono);
    font-size: 11px;
    padding: 1px 6px;
    border: 1px solid var(--line-strong);
    border-bottom-width: 2px;
    border-radius: 4px;
    background: var(--raised);
    white-space: nowrap;
  }
</style>
