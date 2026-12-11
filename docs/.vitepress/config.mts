import { readFileSync } from "node:fs";
import { defineConfig, type DefaultTheme } from "vitepress";
import groups from "../guide/order.json" with { type: "json" };

const title = (page: string) =>
  readFileSync(new URL(`../guide/${page}.md`, import.meta.url), "utf8").match(/^# (.+)$/m)![1];

const sidebar: DefaultTheme.SidebarItem[] = groups.map((g) => ({
  text: g.text,
  items: g.items.map((page) => ({ text: title(page), link: `/guide/${page}` })),
}));

export default defineConfig({
  title: "Wyvern DDP",
  description: "Assemble audio into a Red Book CD master and write DDP 2.00 images for replication.",
  lang: "en-GB",
  base: "/wyvern-ddp/",
  cleanUrls: true,
  lastUpdated: true,
  head: [["link", { rel: "icon", type: "image/png", href: "/wyvern-ddp/favicon.png" }]],
  themeConfig: {
    logo: "/icon.png",
    nav: [
      { text: "Guide", link: "/guide/introduction" },
      { text: "Download", link: "https://github.com/DonQuinleone/wyvern-ddp/releases" },
    ],
    sidebar: { "/guide/": sidebar },
    search: { provider: "local" },
    outline: { level: [2, 3], label: "On this page" },
    socialLinks: [{ icon: "github", link: "https://github.com/DonQuinleone/wyvern-ddp" }],
    editLink: {
      pattern: "https://github.com/DonQuinleone/wyvern-ddp/edit/master/docs/:path",
      text: "Edit this page on GitHub",
    },
    footer: { message: "Released under the MIT licence." },
  },
});
