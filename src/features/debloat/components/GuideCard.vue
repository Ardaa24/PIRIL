<script setup lang="ts">
import { ref } from "vue";
import BaseButton from "../../../components/ui/BaseButton.vue";
import { toErrorMessage } from "../../../core/errors";
import { openSettingsPage } from "../api";
import type { SettingsPage } from "../types";

/** Pırıl'ın kendisinin değiştirmediği, Windows Ayarlar'da yapılan bir iş için rehber. */
const props = defineProps<{ title: string; page: SettingsPage; buttonLabel: string }>();

const error = ref<string | null>(null);

async function open(): Promise<void> {
  try {
    await openSettingsPage(props.page);
    error.value = null;
  } catch (cause) {
    error.value = toErrorMessage(cause, "Ayarlar açılamadı.");
  }
}
</script>

<template>
  <article class="guide">
    <h3 class="guide__title">{{ title }}</h3>
    <slot />
    <p v-if="error" class="guide__error" role="alert">{{ error }}</p>
    <div class="guide__actions">
      <BaseButton @click="open">{{ buttonLabel }}</BaseButton>
      <slot name="actions" />
    </div>
  </article>
</template>

<style scoped>
.guide {
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
  padding: var(--space-4) var(--space-5);
  border: 1px solid var(--color-line);
  border-radius: var(--radius-lg);
  background: var(--color-surface);
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}

.guide__title {
  color: var(--color-text);
  font-size: var(--text-md);
}

.guide__actions {
  display: flex;
  flex-wrap: wrap;
  gap: var(--space-2);
}

.guide__error {
  color: var(--color-danger);
}
</style>
