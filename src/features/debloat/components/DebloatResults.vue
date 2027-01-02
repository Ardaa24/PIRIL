<script setup lang="ts">
import { computed } from "vue";
import ResultPanel from "../../../components/ui/ResultPanel.vue";
import type { ResultItem } from "../../../components/ui/types";
import { DEBLOAT_OUTCOME_TEXT, type DebloatOutcome, type DebloatResult } from "../types";

const props = defineProps<{ results: DebloatResult[] }>();
defineEmits<{ dismiss: [] }>();

const TONE: Record<DebloatOutcome, ResultItem["tone"]> = {
  changed: "success",
  pendingRestart: "success",
  declined: "info",
  alreadyOff: "info",
  notFound: "info",
  failed: "error",
  unverified: "error",
};

const items = computed(() =>
  props.results.map((result) => ({
    key: result.id,
    name: result.name,
    tone: TONE[result.outcome],
    // Bu ekranda yalnızca kapatma yapılır; Geçmiş ise iki yönü de gösterir.
    outcome: result.outcome === "changed" ? "Kapatıldı" : DEBLOAT_OUTCOME_TEXT[result.outcome],
    message: result.message,
  })),
);

function has(outcome: DebloatOutcome): boolean {
  return props.results.some((result) => result.outcome === outcome);
}

const title = computed(() => {
  const count = props.results.filter(
    (result) => result.outcome === "changed" || result.outcome === "pendingRestart",
  ).length;
  if (count > 0) return `${count} öğe kapatıldı`;
  return has("unverified") ? "Sonuç doğrulanamadı" : "Hiçbir şey değişmedi";
});

const lead = computed(() => {
  if (has("pendingRestart")) {
    return "Bazıları bilgisayarı yeniden başlatınca tamamlanacak; zamanını sen seç. Geçmiş ekranından geri alabilirsin.";
  }
  if (has("changed")) return "Geçmiş ekranından geri alabilirsin.";
  if (has("unverified")) return "Biraz bekleyip listeyi yenile ve öğelerin şu anki durumuna bak.";
  return has("declined")
    ? "Yönetici izni verilmediği için hiçbir şeye dokunulmadı."
    : "Nedenleri aşağıda.";
});
</script>

<template>
  <ResultPanel :title="title" :lead="lead" :items="items" @dismiss="$emit('dismiss')" />
</template>
