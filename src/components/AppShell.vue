<script setup lang="ts">
import ThemeSwitch from "./ThemeSwitch.vue";
import type { Section } from "../app/sections";

defineProps<{
  sections: readonly Section[];
}>();

/** Etkin bölümün kimliği (v-model). */
const activeId = defineModel<string>({ required: true });
</script>

<template>
  <div class="shell">
    <aside class="shell__sidebar">
      <p class="wordmark" aria-label="Pırıl">pırıl<span class="wordmark__dot">.</span></p>

      <nav class="nav" aria-label="Bölümler">
        <button
          v-for="section in sections"
          :key="section.id"
          type="button"
          class="nav__item"
          :aria-current="section.id === activeId ? 'page' : undefined"
          :disabled="!section.view"
          @click="activeId = section.id"
        >
          {{ section.label }}
        </button>
      </nav>

      <div class="shell__footer">
        <ThemeSwitch />
      </div>
    </aside>

    <main class="shell__main">
      <slot />
    </main>
  </div>
</template>

<style scoped>
.shell {
  display: grid;
  grid-template-columns: 13.5rem 1fr;
  height: 100%;
}

.shell__sidebar {
  display: flex;
  flex-direction: column;
  gap: var(--space-5);
  padding: var(--space-5) var(--space-3);
  border-right: 1px solid var(--color-line);
}

.wordmark {
  padding: 0 var(--space-3);
  font-size: var(--text-lg);
  font-weight: var(--weight-bold);
  letter-spacing: var(--tracking-tight);
}

.wordmark__dot {
  color: var(--color-accent);
}

.nav {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.nav__item {
  padding: var(--space-2) var(--space-3);
  border: none;
  border-radius: var(--radius);
  background: transparent;
  color: var(--color-text-muted);
  text-align: left;
  cursor: pointer;
  transition: background-color var(--dur-fast) var(--ease-out);
}

.nav__item:hover:not(:disabled) {
  background: var(--color-surface-sunken);
  color: var(--color-text);
}

.nav__item[aria-current="page"] {
  background: var(--color-surface-sunken);
  color: var(--color-text);
  font-weight: var(--weight-medium);
}

.nav__item:disabled {
  color: var(--color-text-subtle);
  cursor: default;
}

.shell__footer {
  margin-top: auto;
  padding: 0 var(--space-2);
}

.shell__main {
  overflow-y: auto;
  padding: var(--space-6) var(--space-7);
}
</style>
