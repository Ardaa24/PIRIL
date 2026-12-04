<script setup lang="ts">
import { computed } from "vue";
import SegmentedControl from "./ui/SegmentedControl.vue";
import type { SegmentOption } from "./ui/types";
import { useTheme, type ThemePreference } from "../core/theme";

const THEME_OPTIONS: readonly SegmentOption<ThemePreference>[] = [
  { value: "system", label: "Sistem" },
  { value: "light", label: "Açık" },
  { value: "dark", label: "Koyu" },
];

const { preference, setPreference } = useTheme();

const selected = computed<ThemePreference>({
  get: () => preference.value,
  set: setPreference,
});
</script>

<template>
  <SegmentedControl v-model="selected" :options="THEME_OPTIONS" label="Tema" />
</template>
