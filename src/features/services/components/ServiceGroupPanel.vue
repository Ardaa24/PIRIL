<script setup lang="ts">
import { ref, watch } from "vue";
import { formatCount } from "../../../core/format";
import { GROUP_TEXT, type ServiceGroup } from "../types";

/**
 * Açılıp kapanan servis grubu. Yüzlerce satırlık gruplar kapalı başlar; arama sırasında
 * hepsi açılır, arama bitince kullanıcının bıraktığı hâle döner.
 */
const props = defineProps<{
  group: ServiceGroup;
  count: number;
  changeable: number;
  searching: boolean;
}>();

const userOpen = ref(props.group === "recommended");
const open = ref(userOpen.value || props.searching);

watch(
  () => props.searching,
  (searching) => {
    open.value = searching || userOpen.value;
  },
);

function toggle(): void {
  open.value = !open.value;
  if (!props.searching) userOpen.value = open.value;
}
</script>

<template>
  <section class="group">
    <h2 class="group__heading">
      <button
        type="button"
        class="group__toggle"
        :aria-expanded="open"
        :aria-controls="`services-${group}`"
        @click="toggle"
      >
        <svg
          class="group__chevron"
          :class="{ 'group__chevron--open': open }"
          viewBox="0 0 16 16"
          aria-hidden="true"
        >
          <path d="M6 3.5 10.5 8 6 12.5" fill="none" stroke="currentColor" stroke-width="1.75" />
        </svg>
        {{ GROUP_TEXT[group].title }}
        <span class="group__count num">
          {{ formatCount(count) }}
          <template v-if="group !== 'protected' && changeable > 0">
            · {{ formatCount(changeable) }} değiştirilebilir
          </template>
        </span>
      </button>
    </h2>
    <p class="group__lead">{{ GROUP_TEXT[group].lead }}</p>
    <ul v-if="open" :id="`services-${group}`" class="panel">
      <slot />
    </ul>
  </section>
</template>

<style scoped>
.group {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
}

.group__heading {
  font-size: var(--text-md);
}

.group__toggle {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  padding: 0;
  border: none;
  border-radius: var(--radius);
  background: none;
  color: inherit;
  font: inherit;
  cursor: pointer;
}

.group__toggle:focus-visible {
  outline: 2px solid var(--color-accent);
  outline-offset: 2px;
}

.group__chevron {
  width: 1rem;
  height: 1rem;
  color: var(--color-text-muted);
}

.group__chevron--open {
  transform: rotate(90deg);
}

.group__count {
  color: var(--color-text-subtle);
  font-size: var(--text-sm);
  font-weight: var(--weight-regular);
}

.group__lead {
  max-width: 44rem;
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}

.panel {
  margin: 0;
  padding: 0;
  list-style: none;
  border: 1px solid var(--color-line);
  border-radius: var(--radius-lg);
  background: var(--color-surface);
  overflow: hidden;
}
</style>
