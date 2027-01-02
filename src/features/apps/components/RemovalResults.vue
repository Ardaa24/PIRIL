<script setup lang="ts">
import { computed } from "vue";
import ResultPanel from "../../../components/ui/ResultPanel.vue";
import type { ResultItem } from "../../../components/ui/types";
import { OUTCOME_TEXT, type RemovalOutcome, type RemovalResult } from "../types";

const props = defineProps<{ results: RemovalResult[] }>();
defineEmits<{ dismiss: [] }>();

const TONE: Record<RemovalOutcome, ResultItem["tone"]> = {
  removed: "success",
  alreadyRemoved: "info",
  protected: "info",
  notFound: "info",
  inUse: "error",
  failed: "error",
};

const removedCount = computed(
  () => props.results.filter((result) => result.outcome === "removed").length,
);
const title = computed(() =>
  removedCount.value > 0
    ? `${removedCount.value} uygulama kaldırıldı`
    : "Hiçbir uygulama kaldırılmadı",
);
const items = computed(() =>
  props.results.map((result) => ({
    key: result.familyName,
    name: result.displayName,
    tone: TONE[result.outcome],
    outcome: OUTCOME_TEXT[result.outcome],
    message: result.message,
  })),
);
</script>

<template>
  <ResultPanel
    :title="title"
    lead="Kaldırılanları Geçmiş ekranından geri getirebilirsin."
    :items="items"
    @dismiss="$emit('dismiss')"
  />
</template>
