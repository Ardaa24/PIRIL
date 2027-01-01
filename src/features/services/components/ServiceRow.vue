<script setup lang="ts">
import { computed } from "vue";
import { PROTECTED_TEXT, START_TYPE_TEXT, STATE_TEXT, type ServiceInfo } from "../types";

const props = defineProps<{
  service: ServiceInfo;
  checked: boolean;
  disabled: boolean;
}>();

defineEmits<{ toggle: [] }>();

const changeable = computed(() => props.service.changeTo !== null);

/** Seçilemeyen satırda nedeni. */
const note = computed(() => {
  const { protectedReason, changeTo, catalog, publisher } = props.service;
  if (protectedReason) return PROTECTED_TEXT[protectedReason];
  if (changeTo !== null) return null;
  return catalog || publisher === "thirdParty"
    ? "Açılışta kendiliğinden başlamıyor; değişiklik gerekmez"
    : "Sadece görüntülenir";
});
</script>

<template>
  <li class="row" :class="{ 'row--fixed': !changeable }">
    <component :is="changeable ? 'label' : 'div'" class="row__body">
      <input
        v-if="changeable"
        class="row__check"
        type="checkbox"
        :checked="checked"
        :disabled="disabled"
        @change="$emit('toggle')"
      />
      <span v-else class="row__check" aria-hidden="true"></span>
      <span class="row__main">
        <span class="row__name">{{ service.displayName }}</span>
        <span class="row__short">{{ service.name }}</span>
        <template v-if="service.catalog">
          <span class="row__text">{{ service.catalog.purpose }}</span>
          <span v-if="changeable" class="row__text row__text--effect">
            {{ service.catalog.effect }}
          </span>
        </template>
        <span
          v-else-if="service.description"
          class="row__text row__text--clamped"
          :title="service.description"
        >
          {{ service.description }}
        </span>
        <span v-if="note" class="row__note">{{ note }}</span>
      </span>
      <span class="row__side">
        <span class="row__type">
          {{ START_TYPE_TEXT[service.startType] }}
          <template v-if="service.changeTo">
            <span class="row__arrow">→</span>
            <strong>{{ START_TYPE_TEXT[service.changeTo] }}</strong>
          </template>
        </span>
        <span class="row__state" :class="`row__state--${service.state}`">
          {{ STATE_TEXT[service.state] }}
        </span>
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
  overflow-wrap: anywhere;
}

.row--fixed .row__name {
  color: var(--color-text-muted);
}

.row__short {
  color: var(--color-text-subtle);
  font-family: var(--font-mono);
  font-size: var(--text-xs);
  overflow-wrap: anywhere;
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

.row__text--clamped {
  display: -webkit-box;
  overflow: hidden;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 2;
}

.row__note {
  margin-top: var(--space-1);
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
  text-align: right;
}

.row__type strong {
  color: var(--color-text);
  font-weight: var(--weight-medium);
}

.row__arrow {
  margin: 0 0.35em 0 0.1em;
  color: var(--color-text-subtle);
}

.row__state {
  color: var(--color-text-subtle);
  font-size: var(--text-xs);
}

.row__state--running {
  color: var(--color-success);
}
</style>
