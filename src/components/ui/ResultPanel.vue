<script setup lang="ts">
import { useId } from "vue";
import BaseButton from "./BaseButton.vue";
import type { ResultItem } from "./types";

/** Sistem değiştiren bir işlemin sonucu: özet ve öğe öğe ne olduğu. */
defineProps<{ title: string; lead: string; items: readonly ResultItem[] }>();
defineEmits<{ dismiss: [] }>();

const titleId = useId();
</script>

<template>
  <section class="results" :aria-labelledby="titleId" role="status">
    <header class="results__header">
      <div>
        <h2 :id="titleId" class="results__title num">{{ title }}</h2>
        <p class="results__lead">{{ lead }}</p>
      </div>
      <BaseButton variant="ghost" @click="$emit('dismiss')">Kapat</BaseButton>
    </header>
    <ul class="results__list">
      <li v-for="item in items" :key="item.key" class="result">
        <span class="result__dot" :class="`result__dot--${item.tone}`" aria-hidden="true"></span>
        <span class="result__main">
          <span class="result__name">{{ item.name }}</span>
          <span v-if="item.message" class="result__message">{{ item.message }}</span>
        </span>
        <span class="result__outcome">{{ item.outcome }}</span>
      </li>
    </ul>
  </section>
</template>

<style scoped>
.results {
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
  padding: var(--space-4) var(--space-5);
  border: 1px solid var(--color-line);
  border-radius: var(--radius-lg);
  background: var(--color-surface);
}

.results__header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: var(--space-4);
}

.results__title {
  font-size: var(--text-md);
}

.results__lead {
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}

.results__list {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
  margin: 0;
  padding: 0;
  list-style: none;
}

.result {
  display: flex;
  align-items: flex-start;
  gap: var(--space-3);
  font-size: var(--text-sm);
}

.result__dot {
  flex-shrink: 0;
  width: 0.5rem;
  height: 0.5rem;
  margin-top: 0.4rem;
  border-radius: 50%;
  background: var(--color-line-strong);
}

.result__dot--success {
  background: var(--color-success);
}

.result__dot--error {
  background: var(--color-danger);
}

.result__main {
  display: flex;
  flex: 1;
  flex-direction: column;
  min-width: 0;
}

.result__message {
  color: var(--color-text-subtle);
  font-size: var(--text-xs);
  overflow-wrap: anywhere;
}

.result__outcome {
  flex-shrink: 0;
  color: var(--color-text-muted);
}
</style>
