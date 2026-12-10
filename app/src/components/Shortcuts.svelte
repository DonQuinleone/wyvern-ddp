<script lang="ts">
  import { app } from "../lib/store.svelte";
  import Dialog from "./Dialog.svelte";

  const GROUPS: [string, [string, string][]][] = [
    ["Playback", [["Space", "Play or stop"], ["Return", "Play the selected track from its start"], ["Left / Right", "Previous or next marker"], ["Home / End", "Start or end of the disc"], ["C", "Cycle the range set on the ruler"], ["T", "Preview the transition into the selected track"]]],
    ["Editing", [["M", "Add a track marker at the playhead"], ["I", "Add an index at the playhead"], ["S", "Split clips at the playhead"], ["Delete", "Delete the selected clips or track marker"], ["Esc", "Clear the selection"], ["⌘Z / ⇧⌘Z", "Undo or redo"], ["⌘A", "Select every clip"]]],
    ["Timeline", [["+ / -", "Zoom in or out"], ["⌘0", "Zoom to fit"], ["⌘ + scroll", "Zoom around the pointer"], ["Shift + scroll", "Scroll sideways"], ["Drag on the ruler", "Set the cycle range"], ["Alt + drag a track marker", "Move it without its pause"], ["Double-click the marker strip", "Add a track"]]],
    ["Projects", [["⌘N / ⌘O / ⌘S", "New, open or save"], ["⌘I", "Add audio files"], ["⇧⌘D", "Write a DDP image"], ["⇧⌘E", "Export tracks"], ["⌘,", "Settings"]]],
  ];
</script>

<Dialog title="Keyboard shortcuts" wide onclose={() => (app.dialog = null)}>
  <p class="note">Single-key shortcuts are ignored while you are typing in a field.</p>
  <div class="cols">
    {#each GROUPS as [g, rows] (g)}
      <section>
        <h4>{g}</h4>
        <dl>
          {#each rows as [k, d] (k)}<dt><kbd>{k}</kbd></dt><dd>{d}</dd>{/each}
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
