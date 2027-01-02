<script setup lang="ts">
/** Onay penceresindeki "önce geri yükleme noktası oluştur" seçimi ve oluşmadıysa nedeni. */
defineProps<{ disabled: boolean; notice: string | null }>();

const wanted = defineModel<boolean>({ required: true });
</script>

<template>
  <label class="restore">
    <input v-model="wanted" class="restore__check" type="checkbox" :disabled="disabled" />
    <span>
      Önce geri yükleme noktası oluştur
      <span class="restore__hint"><slot /></span>
    </span>
  </label>
  <p v-if="notice" class="restore__notice" role="alert">{{ notice }}</p>
</template>

<style scoped>
.restore {
  display: flex;
  align-items: flex-start;
  gap: var(--space-3);
  color: var(--color-text);
  cursor: pointer;
}

.restore__check {
  width: 1rem;
  height: 1rem;
  margin: 0.2rem 0 0;
  accent-color: var(--color-accent-strong);
}

.restore__hint {
  display: block;
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}

.restore__notice {
  padding: var(--space-3) var(--space-4);
  border-radius: var(--radius);
  background: var(--color-danger-soft);
  color: var(--color-danger);
}
</style>
