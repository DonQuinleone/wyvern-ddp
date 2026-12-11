<script lang="ts">
  import { marked } from "marked";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import groups from "../../../docs/guide/order.json";
  import { app } from "../lib/store.svelte";
  import Dialog from "./Dialog.svelte";

  // The guide pages of the documentation site ship with the app, so they are trusted content.
  const files = import.meta.glob<string>("../../../docs/guide/*.md", { query: "?raw", import: "default", eager: true });
  const pages = groups
    .flatMap((g) => g.items)
    .filter((page) => page !== "installation")
    .map((page) => {
      const md = files[`../../../docs/guide/${page}.md`];
      return { page, title: md.match(/^# (.+)$/m)![1], html: marked.parse(md.replace(/^<Shot [^>]*\/>\n*/gm, ""), { async: false }) };
    });
  let body: HTMLDivElement;

  const slug = (t: string) => t.toLowerCase().trim().replace(/[^\w\s-]/g, "").replace(/\s+/g, "-");

  function go(page: string, anchor = "") {
    const section = body.querySelector(`section[data-page="${page}"]`);
    if (!section) return void openUrl(`https://donquinleone.github.io/wyvern-ddp/guide/${page}${anchor && "#" + anchor}`);
    const target = anchor ? [...(section?.querySelectorAll("h2, h3") ?? [])].find((el) => slug(el.textContent ?? "") === anchor) : section;
    (target ?? section)?.scrollIntoView({ block: "start" });
  }

  // Links between guide pages are relative (./tracks#anchor); marked emits no heading ids, so match by slug.
  function follow(e: MouseEvent) {
    const a = (e.target as HTMLElement).closest("a");
    const href = a?.getAttribute("href");
    if (!href) return;
    e.preventDefault();
    if (/^https?:/.test(href)) return void openUrl(href);
    const [path, anchor = ""] = href.split("#");
    const page = path.replace(/^\.\//, "") || a!.closest("section")?.getAttribute("data-page") || "";
    go(page, anchor);
  }
</script>

<Dialog title="Wyvern DDP manual" width={980} onclose={() => (app.dialog = null)}>
  <div class="manual">
    <nav>
      {#each pages as p (p.page)}<button class="ghost" onclick={() => go(p.page)}>{p.title}</button>{/each}
    </nav>
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div class="body" bind:this={body} onclick={follow}>
      {#each pages as p (p.page)}<section data-page={p.page}>{@html p.html}</section>{/each}
    </div>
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
    font-size: 17px;
    margin: 28px 0 8px;
  }
  .body section:first-child :global(h1) {
    margin-top: 0;
  }
  .body :global(h2) {
    font-size: 14px;
    margin: 18px 0 6px;
  }
  .body :global(h3) {
    font-size: 13px;
    margin: 14px 0 6px;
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
