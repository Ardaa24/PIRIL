<script setup lang="ts">
import { formatPercent } from "../../../core/format";
import type { ProcessGroup } from "../types";

defineProps<{ processes: readonly ProcessGroup[] }>();

/** %0,4 gibi küçük değerler "%0" yerine "<%1" olarak gösterilir. */
function formatCpu(value: number): string {
  return value > 0 && value < 1 ? `<${formatPercent(1)}` : formatPercent(value);
}
</script>

<template>
  <table class="table">
    <thead>
      <tr>
        <th scope="col">Program</th>
        <th scope="col" class="table__num" aria-sort="descending">İşlemci</th>
      </tr>
    </thead>
    <tbody>
      <tr v-for="process in processes" :key="process.name">
        <td class="table__name">
          {{ process.name }}
          <span v-if="process.processCount > 1" class="table__count num">
            ×{{ process.processCount }}
          </span>
        </td>
        <td class="table__num num">{{ formatCpu(process.cpuPercent) }}</td>
      </tr>
    </tbody>
  </table>
</template>

<style scoped src="./table.css"></style>
