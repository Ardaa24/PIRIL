<script setup lang="ts">
import { formatBytes, formatPercent } from "../../../core/format";
import type { ProcessGroup, ProcessSort } from "../types";

defineProps<{
  processes: readonly ProcessGroup[];
  sort: ProcessSort;
}>();

/** %0,4 gibi küçük değerler "%0" yerine "<%1" olarak gösterilir. */
function formatCpu(value: number): string {
  return value > 0 && value < 1 ? `<${formatPercent(1)}` : formatPercent(value);
}
</script>

<template>
  <table class="table">
    <thead>
      <tr>
        <th scope="col">Uygulama</th>
        <th scope="col" class="table__num" :aria-sort="sort === 'cpu' ? 'descending' : undefined">
          İşlemci
        </th>
        <th
          scope="col"
          class="table__num"
          :aria-sort="sort === 'memory' ? 'descending' : undefined"
        >
          Bellek
        </th>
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
        <td class="table__num num" :class="{ 'table__num--active': sort === 'cpu' }">
          {{ formatCpu(process.cpuPercent) }}
        </td>
        <td class="table__num num" :class="{ 'table__num--active': sort === 'memory' }">
          {{ formatBytes(process.memoryBytes) }}
        </td>
      </tr>
    </tbody>
  </table>
</template>

<style scoped>
.table {
  width: 100%;
  border-collapse: collapse;
}

th {
  padding: var(--space-2) var(--space-3);
  border-bottom: 1px solid var(--color-line);
  color: var(--color-text-muted);
  font-size: var(--text-sm);
  font-weight: var(--weight-medium);
  text-align: left;
}

td {
  padding: var(--space-2) var(--space-3);
  border-bottom: 1px solid var(--color-line);
}

tbody tr:last-child td {
  border-bottom: none;
}

.table__name {
  max-width: 0;
  width: 60%;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.table__count {
  margin-left: var(--space-1);
  color: var(--color-text-subtle);
  font-size: var(--text-xs);
}

.table__num {
  text-align: right;
  white-space: nowrap;
  color: var(--color-text-muted);
}

.table__num--active {
  color: var(--color-text);
  font-weight: var(--weight-medium);
}
</style>
