<script setup lang="ts">
import { ref, watch } from "vue";
import BaseButton from "./BaseButton.vue";

/**
 * Sistem değiştiren her işlemden önce gösterilen onay penceresi.
 * Tarayıcının yerleşik <dialog> elemanını kullanır: odak tuzağı, Esc ile kapatma ve
 * arka planı pasifleştirme ücretsiz gelir.
 */
const props = withDefaults(
  defineProps<{
    open: boolean;
    title: string;
    confirmLabel: string;
    cancelLabel?: string;
    busy?: boolean;
    /** Geri alınamayan işlemlerde "danger". */
    confirmVariant?: "primary" | "danger";
  }>(),
  { cancelLabel: "Vazgeç", busy: false, confirmVariant: "primary" },
);

const emit = defineEmits<{ confirm: []; cancel: [] }>();

const dialog = ref<HTMLDialogElement | null>(null);

watch(
  () => props.open,
  (open) => {
    const element = dialog.value;
    if (!element) return;
    if (open && !element.open) element.showModal();
    if (!open && element.open) element.close();
  },
  { flush: "post" },
);

/** Esc tuşu: İşlem sürerken kapatılmaz; yoksa vazgeçilmiş sayılır. */
function handleCancel(event: Event): void {
  event.preventDefault();
  if (!props.busy) emit("cancel");
}
</script>

<template>
  <dialog ref="dialog" class="dialog" aria-labelledby="dialog-title" @cancel="handleCancel">
    <h2 id="dialog-title" class="dialog__title">{{ title }}</h2>
    <div class="dialog__body">
      <slot />
    </div>
    <div class="dialog__actions">
      <BaseButton :disabled="busy" @click="emit('cancel')">{{ cancelLabel }}</BaseButton>
      <BaseButton :variant="confirmVariant" :disabled="busy" @click="emit('confirm')">
        {{ confirmLabel }}
      </BaseButton>
    </div>
  </dialog>
</template>

<style scoped>
.dialog {
  width: min(32rem, calc(100vw - var(--space-6)));
  padding: var(--space-5);
  border: 1px solid var(--color-line);
  border-radius: var(--radius-lg);
  background: var(--color-surface);
  color: var(--color-text);
  box-shadow: var(--shadow-pop);
}

.dialog::backdrop {
  background: rgb(0 0 0 / 0.35);
}

.dialog[open] {
  animation: dialog-in var(--dur) var(--ease-out);
}

@keyframes dialog-in {
  from {
    opacity: 0;
    transform: translateY(6px) scale(0.98);
  }
}

.dialog__title {
  font-size: var(--text-lg);
}

.dialog__body {
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
  margin: var(--space-3) 0 var(--space-5);
  color: var(--color-text-muted);
}

.dialog__actions {
  display: flex;
  justify-content: flex-end;
  gap: var(--space-2);
}
</style>
