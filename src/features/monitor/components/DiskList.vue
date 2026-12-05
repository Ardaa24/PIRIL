<script setup lang="ts">
import MeterBar from "../../../components/ui/MeterBar.vue";
import { formatBytes, formatPercent, toPercent } from "../../../core/format";
import type { DiskUsage } from "../types";

defineProps<{
  disks: readonly DiskUsage[];
}>();
</script>

<template>
  <ul class="disks">
    <li v-for="disk in disks" :key="disk.mountPoint" class="disk">
      <div class="disk__head">
        <span class="disk__name">
          {{ disk.mountPoint }}
          <span v-if="disk.name !== disk.mountPoint" class="disk__label">{{ disk.name }}</span>
        </span>
        <span class="disk__value num">
          {{ formatPercent(toPercent(disk.usedBytes, disk.totalBytes)) }}
        </span>
      </div>
      <MeterBar
        :value="toPercent(disk.usedBytes, disk.totalBytes)"
        :label="`${disk.mountPoint} doluluk`"
      />
      <p class="disk__detail num">
        {{ formatBytes(disk.totalBytes - disk.usedBytes) }} boş ·
        {{ formatBytes(disk.totalBytes) }} toplam
      </p>
    </li>
  </ul>
</template>

<style scoped>
.disks {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(16rem, 1fr));
  gap: var(--space-4);
  margin: 0;
  padding: 0;
  list-style: none;
}

.disk {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
}

.disk__head {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
}

.disk__name {
  font-weight: var(--weight-medium);
}

.disk__label,
.disk__detail {
  color: var(--color-text-muted);
  font-size: var(--text-sm);
  font-weight: var(--weight-regular);
}

.disk__label {
  margin-left: var(--space-2);
}
</style>
