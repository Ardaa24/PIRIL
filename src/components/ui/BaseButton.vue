<script setup lang="ts">
/**
 * Uygulamanın tek buton bileşeni.
 * - primary: ekranın ana eylemi (bir ekranda en fazla bir tane)
 * - secondary: diğer eylemler
 * - ghost: araç çubuğu ve liste içi sessiz eylemler
 * - danger: geri dönüşü zor eylemler (onay ekranıyla birlikte kullanılır)
 */
type ButtonVariant = "primary" | "secondary" | "ghost" | "danger";

withDefaults(
  defineProps<{
    variant?: ButtonVariant;
    type?: "button" | "submit";
  }>(),
  { variant: "secondary", type: "button" },
);
</script>

<template>
  <button :type="type" class="btn" :class="`btn--${variant}`">
    <slot />
  </button>
</template>

<style scoped>
.btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: var(--space-2);
  height: 2.25rem;
  padding: 0 var(--space-4);
  border: 1px solid transparent;
  border-radius: var(--radius);
  font-size: var(--text-base);
  font-weight: var(--weight-medium);
  white-space: nowrap;
  cursor: pointer;
  transition:
    background-color var(--dur-fast) var(--ease-out),
    border-color var(--dur-fast) var(--ease-out),
    transform var(--dur-fast) var(--ease-out);
}

.btn:active {
  transform: scale(0.98);
}

.btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
  transform: none;
}

.btn--primary {
  background: var(--color-accent-strong);
  color: var(--color-on-accent);
}

.btn--primary:hover:not(:disabled) {
  background: var(--color-accent-strong-hover);
}

.btn--secondary {
  background: var(--color-surface);
  border-color: var(--color-line-strong);
}

.btn--secondary:hover:not(:disabled) {
  background: var(--color-surface-sunken);
}

.btn--ghost {
  background: transparent;
}

.btn--ghost:hover:not(:disabled) {
  background: var(--color-surface-sunken);
}

.btn--danger {
  background: var(--color-danger-soft);
  color: var(--color-danger);
}

.btn--danger:hover:not(:disabled) {
  border-color: var(--color-danger);
}
</style>
