<script setup lang="ts">
import { computed } from "vue";
import { formatBytes, formatCount } from "../../../core/format";
import { TARGET_TEXT, categoryState, type CleanupCategory } from "../types";

const props = defineProps<{
  category: CleanupCategory;
  checked: boolean;
  disabled: boolean;
}>();

defineEmits<{ toggle: [] }>();

const text = computed(() => TARGET_TEXT[props.category.target]);
const state = computed(() => categoryState(props.category));
</script>

<template>
  <li class="row" :class="{ 'row--disabled': disabled }">
    <label class="row__label">
      <input
        class="row__check"
        type="checkbox"
        :checked="checked"
        :disabled="disabled"
        @change="$emit('toggle')"
      />
      <span class="row__main">
        <span class="row__name">{{ text.label }}</span>
        <span class="row__description">{{ text.description }}</span>
        <span class="row__path" :title="category.path">{{ category.path }}</span>
      </span>
      <span class="row__size num">
        <template v-if="state === 'locked'">Kilitli</template>
        <template v-else-if="state === 'clean'">Temiz</template>
        <template v-else>
          <strong>{{ formatBytes(category.totalBytes) }}</strong>
          <span class="row__count">{{ formatCount(category.fileCount) }} dosya</span>
        </template>
      </span>
    </label>
  </li>
</template>

<style scoped>
.row {
  border-bottom: 1px solid var(--color-line);
}

.row:last-child {
  border-bottom: none;
}

.row__label {
  display: flex;
  align-items: flex-start;
  gap: var(--space-3);
  padding: var(--space-3) var(--space-4);
  cursor: pointer;
  transition: background-color var(--dur-fast) var(--ease-out);
}

.row:not(.row--disabled) .row__label:hover {
  background: var(--color-surface-sunken);
}

.row--disabled .row__label {
  cursor: default;
}

.row__check {
  width: 1rem;
  height: 1rem;
  margin: 0.2rem 0 0;
  accent-color: var(--color-accent-strong);
  cursor: inherit;
}

.row__main {
  display: flex;
  flex: 1;
  flex-direction: column;
  min-width: 0;
}

.row__name {
  font-weight: var(--weight-medium);
}

.row--disabled .row__name {
  color: var(--color-text-muted);
}

.row__description {
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}

.row__path {
  overflow: hidden;
  color: var(--color-text-subtle);
  font-family: var(--font-mono);
  font-size: var(--text-xs);
  text-overflow: ellipsis;
  white-space: nowrap;
}

.row__size {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  flex-shrink: 0;
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}

.row__size strong {
  color: var(--color-text);
  font-size: var(--text-base);
  font-weight: var(--weight-medium);
}

.row__count {
  font-size: var(--text-xs);
}
</style>
