<script setup lang="ts">
/**
 * Açık/kapalı anahtarı. Durumu kendisi değiştirmez: tıklanınca `toggle` yayar ve
 * üst bileşen (örn. onay penceresinden sonra) `checked` değerini günceller.
 * Böylece sistem değiştiren işlemler onaysız gerçekleşemez.
 */
defineProps<{
  checked: boolean;
  label: string;
  disabled?: boolean;
}>();

defineEmits<{ toggle: [] }>();
</script>

<template>
  <button
    type="button"
    role="switch"
    class="switch"
    :aria-checked="checked"
    :aria-label="label"
    :disabled="disabled"
    @click="$emit('toggle')"
  >
    <span class="switch__thumb" aria-hidden="true"></span>
  </button>
</template>

<style scoped>
.switch {
  position: relative;
  flex-shrink: 0;
  width: 2.25rem;
  height: 1.25rem;
  padding: 0;
  border: none;
  border-radius: var(--radius-full);
  background: var(--color-line-strong);
  cursor: pointer;
  transition: background-color var(--dur) var(--ease-out);
}

.switch[aria-checked="true"] {
  background: var(--color-accent-strong);
}

.switch:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.switch__thumb {
  position: absolute;
  top: 2px;
  left: 2px;
  width: 1rem;
  height: 1rem;
  border-radius: 50%;
  background: var(--color-surface);
  box-shadow: 0 1px 2px var(--shadow-color);
  transition: transform var(--dur) var(--ease-out);
}

.switch[aria-checked="true"] .switch__thumb {
  transform: translateX(1rem);
}
</style>
