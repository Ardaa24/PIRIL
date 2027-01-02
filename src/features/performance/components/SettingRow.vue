<script setup lang="ts">
/** Bir ayarın adı, açıklaması ve sağında durumu ya da denetimi. */
defineProps<{ name: string; state?: string }>();
</script>

<template>
  <li class="row">
    <div class="row__main">
      <p class="row__name">{{ name }}</p>
      <div class="row__text"><slot /></div>
    </div>
    <div class="row__side">
      <span v-if="state" class="row__state">{{ state }}</span>
      <slot name="control" />
    </div>
  </li>
</template>

<style scoped>
.row {
  display: flex;
  /* Dar pencerede denetim, metni sıkıştırmak yerine alta geçer. */
  flex-wrap: wrap;
  align-items: flex-start;
  justify-content: space-between;
  gap: var(--space-3) var(--space-5);
  padding: var(--space-4) var(--space-5);
  border-bottom: 1px solid var(--color-line);
}

.row:last-child {
  border-bottom: none;
}

.row__main {
  flex: 1 1 16rem;
  min-width: 0;
}

.row__name {
  font-weight: var(--weight-medium);
}

.row__text {
  display: flex;
  flex-direction: column;
  gap: var(--space-1);
  max-width: 34rem;
  margin-top: var(--space-1);
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}

.row__side {
  display: flex;
  flex-shrink: 0;
  flex-direction: column;
  align-items: flex-end;
  gap: var(--space-2);
}

.row__state {
  color: var(--color-text);
  font-size: var(--text-sm);
}
</style>
