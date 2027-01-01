<script setup lang="ts">
import { computed } from "vue";
import BaseButton from "../../../components/ui/BaseButton.vue";
import {
  SERVICE_OUTCOME_TEXT,
  type ServiceChangeOutcome,
  type ServiceChangeResult,
} from "../types";

const props = defineProps<{ results: ServiceChangeResult[] }>();
defineEmits<{ dismiss: [] }>();

const TONE: Record<ServiceChangeOutcome, "success" | "info" | "error"> = {
  changed: "success",
  declined: "info",
  protected: "info",
  notAllowed: "info",
  alreadySet: "info",
  notFound: "info",
  conflict: "info",
  failed: "error",
  unverified: "error",
};

const changedCount = computed(
  () => props.results.filter((result) => result.outcome === "changed").length,
);
const unverified = computed(() =>
  props.results.some((result) => result.outcome === "unverified"),
);

const title = computed(() => {
  if (changedCount.value > 0) return `${changedCount.value} servis değiştirildi`;
  return unverified.value ? "Sonuç doğrulanamadı" : "Hiçbir şey değişmedi";
});
const lead = computed(() => {
  if (changedCount.value > 0) {
    return "Etkisini bilgisayarı yeniden başlatınca görürsün. Geçmiş ekranından geri alabilirsin.";
  }
  if (unverified.value) return "Listeyi yenileyip servislerin şu anki türüne bak.";
  return props.results.some((result) => result.outcome === "declined")
    ? "Yönetici izni verilmediği için servislere dokunulmadı."
    : "Nedenleri aşağıda.";
});
</script>

<template>
  <section class="results" aria-labelledby="service-results-title" role="status">
    <header class="results__header">
      <div>
        <h2 id="service-results-title" class="results__title num">{{ title }}</h2>
        <p class="results__lead">{{ lead }}</p>
      </div>
      <BaseButton variant="ghost" @click="$emit('dismiss')">Kapat</BaseButton>
    </header>
    <ul class="results__list">
      <li v-for="result in results" :key="result.name" class="result">
        <span
          class="result__dot"
          :class="`result__dot--${TONE[result.outcome]}`"
          aria-hidden="true"
        ></span>
        <span class="result__main">
          <span class="result__name">{{ result.displayName }}</span>
          <span v-if="result.message" class="result__message">{{ result.message }}</span>
        </span>
        <span class="result__outcome">{{ SERVICE_OUTCOME_TEXT[result.outcome] }}</span>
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
