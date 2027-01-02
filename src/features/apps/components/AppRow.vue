<script setup lang="ts">
import { computed } from "vue";
import BaseButton from "../../../components/ui/BaseButton.vue";
import { formatBytes } from "../../../core/format";
import { PROTECTED_TEXT, type AppPackage } from "../types";

const props = defineProps<{
  app: AppPackage;
  checked: boolean;
  disabled: boolean;
}>();

defineEmits<{ toggle: []; openSettings: [] }>();

const locked = computed(() => props.app.protectedReason !== null);
</script>

<template>
  <li class="row" :class="{ 'row--disabled': disabled }">
    <label class="row__label">
      <input
        class="row__check"
        type="checkbox"
        :checked="checked"
        :disabled="disabled"
        :aria-describedby="locked ? `reason-${app.familyName}` : undefined"
        @change="$emit('toggle')"
      />
      <span class="row__main">
        <span class="row__name">{{ app.displayName }}</span>
        <span class="row__publisher">{{ app.publisher || "Yayıncı bilinmiyor" }}</span>
        <span
          v-if="app.protectedReason"
          :id="`reason-${app.familyName}`"
          class="row__reason"
        >
          {{ PROTECTED_TEXT[app.protectedReason] }}
        </span>
      </span>
      <span class="row__side num">
        <span v-if="locked" class="chip">Korunuyor</span>
        <template v-else>
          <strong v-if="app.sizeBytes !== null">{{ formatBytes(app.sizeBytes) }}</strong>
          <span v-else class="row__unknown">Boyut bilinmiyor</span>
        </template>
      </span>
    </label>
    <BaseButton
      v-if="!locked"
      class="row__settings"
      variant="ghost"
      :aria-label="`${app.displayName}: arka plan izni`"
      @click="$emit('openSettings')"
    >
      Arka plan izni
    </BaseButton>
  </li>
</template>

<style scoped>
.row {
  display: flex;
  align-items: center;
  border-bottom: 1px solid var(--color-line);
}

.row:last-child {
  border-bottom: none;
}

.row__label {
  display: flex;
  flex: 1;
  min-width: 0;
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

.row__settings {
  flex-shrink: 0;
  margin-right: var(--space-2);
  color: var(--color-text-muted);
  font-size: var(--text-sm);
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
  overflow: hidden;
  font-weight: var(--weight-medium);
  text-overflow: ellipsis;
  white-space: nowrap;
}

.row--disabled .row__name {
  color: var(--color-text-muted);
}

.row__publisher,
.row__reason {
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}

.row__reason {
  color: var(--color-text-subtle);
  font-size: var(--text-xs);
}

.row__side {
  display: flex;
  align-items: flex-end;
  flex-direction: column;
  flex-shrink: 0;
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}

.row__side strong {
  color: var(--color-text);
  font-weight: var(--weight-medium);
}

.row__unknown {
  color: var(--color-text-subtle);
  font-size: var(--text-xs);
}

.chip {
  padding: 0.1rem var(--space-2);
  border-radius: var(--radius-full);
  background: var(--color-surface-sunken);
  color: var(--color-text-muted);
  font-size: var(--text-xs);
}
</style>
