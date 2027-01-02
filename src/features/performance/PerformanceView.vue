<script lang="ts">
import { ref } from "vue";

type Tab = "settings" | "measurement";

/** Bileşenin dışında: başka bölüme gidip dönünce aynı sekme açık kalır. */
const tab = ref<Tab>("settings");
</script>

<script setup lang="ts">
import { defineAsyncComponent } from "vue";
import SegmentedControl from "../../components/ui/SegmentedControl.vue";
import PerformanceSettings from "./PerformanceSettings.vue";

const MeasurementPanel = defineAsyncComponent(() => import("../measurement/MeasurementPanel.vue"));

const TABS = [
  { value: "settings", label: "Ayarlar" },
  { value: "measurement", label: "Ölçüm" },
] as const;
</script>

<template>
  <div class="performance">
    <header class="performance__header">
      <h1 class="performance__title">Performans</h1>
      <SegmentedControl v-model="tab" :options="TABS" label="Performans sekmeleri" />
    </header>
    <PerformanceSettings v-if="tab === 'settings'" />
    <MeasurementPanel v-else />
  </div>
</template>

<style scoped>
.performance {
  display: flex;
  flex-direction: column;
  gap: var(--space-4);
  max-width: 60rem;
  animation: performance-in var(--dur-slow) var(--ease-out);
}

@keyframes performance-in {
  from {
    opacity: 0;
  }
}

.performance__header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-4);
}

.performance__title {
  font-size: var(--text-xl);
}
</style>
