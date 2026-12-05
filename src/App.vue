<script setup lang="ts">
import { computed, ref } from "vue";
import AppShell from "./components/AppShell.vue";
import { DEFAULT_SECTION_ID, SECTIONS } from "./app/sections";

const activeId = ref(DEFAULT_SECTION_ID);
const activeView = computed(() => SECTIONS.find((section) => section.id === activeId.value)?.view);
</script>

<template>
  <AppShell v-model="activeId" :sections="SECTIONS">
    <component :is="activeView" v-if="activeView" />
  </AppShell>
</template>
