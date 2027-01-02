<script setup lang="ts" generic="T extends string">
/**
 * Birkaç seçenekten birini seçmek için yan yana düğmeler (radyo grubu gibi davranır).
 * Genel (generic) yazıldığı için tema seçimi, zaman aralığı vb. her yerde kullanılabilir.
 */
import type { SegmentOption } from "./types";

defineProps<{
  options: readonly SegmentOption<T>[];
  label: string;
  disabled?: boolean;
}>();

const model = defineModel<T>({ required: true });
</script>

<template>
  <div class="segmented" role="radiogroup" :aria-label="label">
    <button
      v-for="option in options"
      :key="option.value"
      type="button"
      role="radio"
      class="segmented__item"
      :aria-checked="model === option.value"
      :disabled="disabled"
      @click="model = option.value"
    >
      {{ option.label }}
    </button>
  </div>
</template>

<style scoped>
.segmented {
  display: inline-flex;
  padding: 2px;
  gap: 2px;
  border-radius: var(--radius);
  background: var(--color-surface-sunken);
}

.segmented__item {
  padding: var(--space-1) var(--space-3);
  border: none;
  border-radius: var(--radius-sm);
  background: transparent;
  color: var(--color-text-muted);
  font-size: var(--text-sm);
  cursor: pointer;
  transition:
    background-color var(--dur-fast) var(--ease-out),
    color var(--dur-fast) var(--ease-out);
}

.segmented__item:disabled {
  cursor: default;
}

.segmented__item:hover:not(:disabled) {
  color: var(--color-text);
}

.segmented__item[aria-checked="true"] {
  background: var(--color-surface);
  color: var(--color-text);
  font-weight: var(--weight-medium);
  box-shadow: 0 0 0 1px var(--color-line);
}
</style>
