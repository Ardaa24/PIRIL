<script setup lang="ts">
/** Tek bir ölçümü gösteren kart: etiket, büyük değer, isteğe bağlı açıklama ve içerik. */
defineProps<{
  label: string;
  value: string;
  detail?: string;
}>();
</script>

<template>
  <article class="metric">
    <p class="metric__label">{{ label }}</p>
    <p class="metric__value num">{{ value }}</p>
    <slot />
    <p v-if="detail" class="metric__detail num">{{ detail }}</p>
  </article>
</template>

<style scoped>
.metric {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
  padding: var(--space-4) var(--space-5);
  border: 1px solid var(--color-line);
  border-radius: var(--radius-lg);
  background: var(--color-surface);
}

.metric__label,
.metric__detail {
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}

.metric__value {
  font-size: var(--text-2xl);
  font-weight: var(--weight-bold);
  letter-spacing: var(--tracking-tight);
  line-height: 1;
}
</style>
