import DefaultTheme from "vitepress/theme";
import "@fontsource/ibm-plex-sans/400.css";
import "@fontsource/ibm-plex-sans/500.css";
import "@fontsource/ibm-plex-sans/600.css";
import "@fontsource/ibm-plex-mono/400.css";
import "./style.css";
import type { Theme } from "vitepress";
import Shot from "./Shot.vue";

export default {
  extends: DefaultTheme,
  enhanceApp({ app }) {
    app.component("Shot", Shot);
  },
} satisfies Theme;
