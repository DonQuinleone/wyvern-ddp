<script setup lang="ts">
import { withBase } from "vitepress";

const props = defineProps<{ name: string; alt: string; only?: "dark" | "light"; wide?: boolean }>();
const src = (theme: string) => withBase(`/screenshots/${props.name}-${theme}.webp`);
</script>

<template>
  <figure class="shot" :class="{ wide }">
    <img v-if="only !== 'dark'" :class="{ 'light-only': !only }" :src="src('light')" :alt="alt" loading="lazy" />
    <img v-if="only !== 'light'" :class="{ 'dark-only': !only }" :src="src('dark')" :alt="only ? alt : ''" loading="lazy" />
  </figure>
</template>
