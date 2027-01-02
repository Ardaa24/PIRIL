<script setup lang="ts">
import { computed } from "vue";
import ResultPanel from "../../../components/ui/ResultPanel.vue";
import type { ResultItem } from "../../../components/ui/types";
import {
  SERVICE_OUTCOME_TEXT,
  type ServiceChangeOutcome,
  type ServiceChangeResult,
} from "../types";

const props = defineProps<{ results: ServiceChangeResult[] }>();
defineEmits<{ dismiss: [] }>();

const TONE: Record<ServiceChangeOutcome, ResultItem["tone"]> = {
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

const items = computed(() =>
  props.results.map((result) => ({
    key: result.name,
    name: result.displayName,
    tone: TONE[result.outcome],
    outcome: SERVICE_OUTCOME_TEXT[result.outcome],
    message: result.message,
  })),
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
  <ResultPanel :title="title" :lead="lead" :items="items" @dismiss="$emit('dismiss')" />
</template>
