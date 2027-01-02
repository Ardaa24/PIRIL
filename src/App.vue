<script setup lang="ts">
import { computed } from "vue";
import AppShell from "./components/AppShell.vue";
import { activeSectionId } from "./app/navigation";
import { SECTIONS } from "./app/sections";

const activeView = computed(
  () => SECTIONS.find((section) => section.id === activeSectionId.value)?.view,
);
</script>

<template>
  <AppShell v-model="activeSectionId" :sections="SECTIONS">
    <component :is="activeView" v-if="activeView" />
  </AppShell>
</template>
