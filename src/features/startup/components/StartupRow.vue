<script setup lang="ts">
import ToggleSwitch from "../../../components/ui/ToggleSwitch.vue";
import { LOCATION_LABELS, LOCK_LABELS, type StartupItem } from "../types";

defineProps<{
  item: StartupItem;
  /** Son değiştirilen satır kısa bir vurguyla belirtilir. */
  justChanged: boolean;
}>();

defineEmits<{ toggle: [] }>();
</script>

<template>
  <li class="row" :class="{ 'row--off': !item.enabled, 'row--changed': justChanged }">
    <div class="row__main">
      <p class="row__name">{{ item.name }}</p>
      <p class="row__meta">
        {{ LOCATION_LABELS[item.location] }}
        <template v-if="item.lock"> · {{ LOCK_LABELS[item.lock] }}</template>
      </p>
      <p class="row__command" :title="item.command">{{ item.command }}</p>
    </div>
    <ToggleSwitch
      :checked="item.enabled"
      :disabled="item.lock !== null"
      :label="`${item.name} Windows açılışında başlasın`"
      @toggle="$emit('toggle')"
    />
  </li>
</template>

<style scoped>
.row {
  display: flex;
  align-items: center;
  gap: var(--space-4);
  padding: var(--space-3) var(--space-4);
  border-bottom: 1px solid var(--color-line);
}

.row:last-child {
  border-bottom: none;
}

/* Değişiklik sonrası küçük bir "ferahlama": vurgu rengi bir kez yanıp söner. */
.row--changed {
  animation: row-refresh var(--dur-slow) var(--ease-out);
}

@keyframes row-refresh {
  from {
    background: var(--color-accent-soft);
  }
}

.row__main {
  flex: 1;
  min-width: 0;
}

.row__name {
  font-weight: var(--weight-medium);
  transition: color var(--dur) var(--ease-out);
}

.row--off .row__name {
  color: var(--color-text-muted);
}

.row__meta {
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}

.row__command {
  overflow: hidden;
  color: var(--color-text-subtle);
  font-family: var(--font-mono);
  font-size: var(--text-xs);
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>
