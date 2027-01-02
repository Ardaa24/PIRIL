<script setup lang="ts">
import { computed } from "vue";
import { formatCount, formatDateTime } from "../../../core/format";
import { METRIC_TEXT, describeVerdict, type MeasurementReport, type Metric } from "../types";

const props = defineProps<{ report: MeasurementReport }>();

const columns = computed(() => [
  { label: "Önce", summary: props.report.before },
  { label: "Sonra", summary: props.report.after },
]);

const EMPTY = "–";

function display(metric: Metric, value: number | null): string {
  return value === null ? EMPTY : METRIC_TEXT[metric].format(value);
}
</script>

<template>
  <div class="panel">
    <table class="table num">
      <thead>
        <tr>
          <th scope="col">Ölçüt</th>
          <th
            v-for="{ label, summary } in columns"
            :key="label"
            scope="col"
            class="table__value"
          >
            {{ label }}
            <span class="table__meta">
              <template v-if="summary">
                {{ formatDateTime(summary.takenAtMs) }}<br />
                {{ formatCount(summary.bootCount) }} açılış
              </template>
              <template v-else>Henüz ölçülmedi</template>
            </span>
          </th>
          <th scope="col">Sonuç</th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="item in report.metrics" :key="item.metric">
          <th scope="row">
            {{ METRIC_TEXT[item.metric].label }}
            <span class="table__meta">{{ METRIC_TEXT[item.metric].detail }}</span>
          </th>
          <td class="table__value">{{ display(item.metric, item.before) }}</td>
          <td class="table__value">{{ display(item.metric, item.after) }}</td>
          <td class="verdict" :class="item.verdict && `verdict--${item.verdict}`">
            {{ describeVerdict(item) }}
          </td>
        </tr>
      </tbody>
    </table>
  </div>
</template>

<style scoped>
.panel {
  border: 1px solid var(--color-line);
  border-radius: var(--radius-lg);
  background: var(--color-surface);
  overflow: hidden;
}

.table {
  width: 100%;
  border-collapse: collapse;
}

.table th,
.table td {
  padding: var(--space-3) var(--space-4);
  text-align: left;
  vertical-align: top;
  font-weight: var(--weight-regular);
}

.table thead th {
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}

.table tbody tr {
  border-top: 1px solid var(--color-line);
}

.table tbody th {
  font-weight: var(--weight-medium);
}

.table .table__value {
  text-align: right;
  white-space: nowrap;
}

.table td.table__value {
  font-size: var(--text-md);
}

.table__meta {
  display: block;
  color: var(--color-text-muted);
  font-size: var(--text-xs);
  font-weight: var(--weight-regular);
}

.table .verdict {
  width: 30%;
  color: var(--color-text-muted);
}

.table .verdict--improved {
  color: var(--color-success);
  font-weight: var(--weight-medium);
}

.table .verdict--worsened {
  color: var(--color-danger);
  font-weight: var(--weight-medium);
}
</style>
