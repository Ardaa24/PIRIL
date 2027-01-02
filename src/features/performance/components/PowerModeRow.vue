<script setup lang="ts">
import { computed } from "vue";
import SegmentedControl from "../../../components/ui/SegmentedControl.vue";
import { POWER_MODE_EFFECT, POWER_MODE_TEXT, type PowerMode, type Reading } from "../types";
import SettingRow from "./SettingRow.vue";

/** Seçim hemen uygulanmaz: `request` yayılır, değer ancak onaydan sonra değişir. */
const props = defineProps<{ name: string; reading: Reading<PowerMode>; disabled: boolean }>();
const emit = defineEmits<{ request: [mode: PowerMode] }>();

const OPTIONS = (["bestEfficiency", "balanced", "bestPerformance"] as const).map((value) => ({
  value,
  label: POWER_MODE_TEXT[value],
}));

const mode = computed(() => (props.reading.status === "known" ? props.reading.value : null));
const state = computed(() => {
  if (mode.value) return undefined;
  return props.reading.status === "unsupported" ? "Ayarlar'dan değiştirilir" : "Okunamadı";
});

function request(next: PowerMode): void {
  if (next !== mode.value) emit("request", next);
}
</script>

<template>
  <SettingRow :name="name" :state="state">
    <p v-if="mode">{{ POWER_MODE_EFFECT[mode] }}</p>
    <p v-else-if="reading.status === 'unsupported'">
      Bu Windows sürümünde programların güç modunu değiştirmesi için belgelenmiş bir yol yok.
    </p>
    <template v-if="mode" #control>
      <SegmentedControl
        :model-value="mode"
        :options="OPTIONS"
        :label="name"
        :disabled="disabled"
        @update:model-value="request"
      />
    </template>
  </SettingRow>
</template>
