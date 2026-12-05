<script setup lang="ts">
import { computed } from "vue";

/**
 * Yüzde göstergesi (CPU, RAM, disk).
 * Genişlik `:style` ile CSSOM üzerinden verilir: satır içi `style="..."` metni
 * CSP tarafından engellenir, CSSOM ataması engellenmez.
 */
const props = defineProps<{
  /** 0-100 arası değer; aralık dışı değerler sınırlanır. */
  value: number;
  label: string;
}>();

const clamped = computed(() => Math.min(100, Math.max(0, props.value)));
</script>

<template>
  <div
    class="meter"
    role="meter"
    :aria-label="label"
    aria-valuemin="0"
    aria-valuemax="100"
    :aria-valuenow="Math.round(clamped)"
  >
    <span class="meter__fill" :style="{ transform: `scaleX(${clamped / 100})` }"></span>
  </div>
</template>

<style scoped>
.meter {
  width: 100%;
  height: 6px;
  border-radius: var(--radius-full);
  background: var(--color-surface-sunken);
  overflow: hidden;
}

/* transform ile ölçekleme yeniden yerleşim (layout) tetiklemez; değer değişimi ucuzdur. */
.meter__fill {
  display: block;
  height: 100%;
  border-radius: inherit;
  background: var(--color-accent);
  transform-origin: left;
  transition: transform var(--dur-slow) var(--ease-out);
}
</style>
