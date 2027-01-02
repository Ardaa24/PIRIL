<script setup lang="ts">
import type { DebloatItem } from "../types";

defineProps<{
  item: DebloatItem;
  checked: boolean;
  /** `false`: zaten kapalı ya da yeniden başlatma bekliyor. */
  selectable: boolean;
  waitingRestart: boolean;
  disabled: boolean;
}>();

defineEmits<{ toggle: [] }>();
</script>

<template>
  <li class="row" :class="{ 'row--fixed': !selectable }">
    <component :is="selectable ? 'label' : 'div'" class="row__body">
      <input
        v-if="selectable"
        class="row__check"
        type="checkbox"
        :checked="checked"
        :disabled="disabled"
        @change="$emit('toggle')"
      />
      <span v-else class="row__check" aria-hidden="true"></span>
      <span class="row__main">
        <span class="row__name">{{ item.name }}</span>
        <span class="row__text">{{ item.purpose }}</span>
        <span v-if="selectable" class="row__text row__text--effect">
          Kapatınca: {{ item.effect }}
        </span>
        <span class="row__note" :class="{ 'row__note--warn': item.reversibility === 'dataLost' }">
          {{
            item.reversibility === "full"
              ? "Geri alınabilir"
              : "Özellik geri açılabilir, silinen veriler geri gelmez"
          }}
        </span>
      </span>
      <span class="row__state">
        {{ waitingRestart ? "Yeniden başlatma bekliyor" : item.state === "on" ? "Açık" : "Kapalı" }}
      </span>
    </component>
  </li>
</template>

<style scoped>
.row {
  border-bottom: 1px solid var(--color-line);
}

.row:last-child {
  border-bottom: none;
}

.row__body {
  display: flex;
  align-items: flex-start;
  gap: var(--space-3);
  padding: var(--space-3) var(--space-4);
}

label.row__body {
  cursor: pointer;
  transition: background-color var(--dur-fast) var(--ease-out);
}

label.row__body:hover {
  background: var(--color-surface-sunken);
}

.row__check {
  flex-shrink: 0;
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

.row--fixed .row__name {
  color: var(--color-text-muted);
}

.row__text {
  margin-top: var(--space-1);
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}

.row__text--effect {
  margin-top: 0;
  color: var(--color-text);
}

.row__note {
  margin-top: var(--space-1);
  color: var(--color-text-subtle);
  font-size: var(--text-xs);
}

.row__note--warn {
  color: var(--color-danger);
}

.row__state {
  flex-shrink: 0;
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}
</style>
