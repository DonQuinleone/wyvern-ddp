<script lang="ts">
  import { marked } from "marked";
  import manual from "../../../docs/manual.md?raw";
  import { app } from "../lib/store.svelte";
  import Dialog from "./Dialog.svelte";

  // The manual ships with the app, so it is trusted content.
  const tokens = marked.lexer(manual);
  const sections = tokens.filter((t) => t.type === "heading" && t.depth === 2).map((t) => (t as { text: string }).text);
  const html = marked.parser(tokens);
  let body: HTMLDivElement;

  function go(i: number) {
    body.querySelectorAll("h2")[i]?.scrollIntoView({ block: "start" });
  }

  const slug = (t: string) => t.toLowerCase().trim().replace(/[^\w\s-]/g, "").replace(/\s+/g, "-");

  // The manual's own contents links point at heading slugs, which marked does not emit as ids.
  function follow(e: MouseEvent) {
    const a = (e.target as HTMLElement).closest("a");
    const href = a?.getAttribute("href");
    if (!href?.startsWith("#")) return;
    e.preventDefault();
    const h = [...body.querySelectorAll("h2, h3")].find((el) => slug(el.textContent ?? "") === href.slice(1));
    h?.scrollIntoView({ block: "start" });
  }
</script>

<Dialog title="Wyvern DDP manual" width={980} onclose={() => (app.dialog = null)}>
  <div class="manual">
    <nav>
      {#each sections as s, i (s)}<button class="ghost" onclick={() => go(i)}>{s}</button>{/each}
    </nav>
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div class="body" bind:this={body} onclick={follow}>{@html html}</div>
  </div>
</Dialog>

<style>
  .manual {
    display: grid;
    grid-template-columns: 200px 1fr;
    gap: 20px;
    height: min(68vh, 640px);
  }
  nav {
    display: flex;
    flex-direction: column;
    gap: 2px;
    overflow: auto;
    border-right: 1px solid var(--line);
    padding-right: 12px;
  }
  nav button {
    text-align: left;
    padding: 5px 8px;
    border-radius: 6px;
    color: var(--muted);
  }
  nav button:hover {
    background: var(--raised);
    color: var(--text);
  }
  .body {
    overflow: auto;
    padding-right: 8px;
    line-height: 1.55;
    max-width: 72ch;
  }
  .body :global(h1) {
    display: none;
  }
  .body :global(h2) {
    font-size: 17px;
    margin: 22px 0 8px;
  }
  .body :global(h2:first-of-type) {
    margin-top: 0;
  }
  .body :global(h3) {
    font-size: 14px;
    margin: 16px 0 6px;
  }
  .body :global(p),
  .body :global(li) {
    color: var(--text);
  }
  .body :global(code) {
    font-family: var(--mono);
    font-size: 0.92em;
  }
  .body :global(table) {
    border-collapse: collapse;
    width: 100%;
    margin: 8px 0 14px;
    font-size: 12.5px;
  }
  .body :global(th),
  .body :global(td) {
    text-align: left;
    vertical-align: top;
    padding: 5px 8px;
    border-bottom: 1px solid var(--line);
  }
  .body :global(th) {
    color: var(--muted);
    font-weight: 500;
  }
</style>
