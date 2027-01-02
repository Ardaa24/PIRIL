<script setup lang="ts">
import { computed, ref, watch } from "vue";
import BaseButton from "../../components/ui/BaseButton.vue";
import MeterBar from "../../components/ui/MeterBar.vue";
import MetricCard from "../../components/ui/MetricCard.vue";
import SegmentedControl from "../../components/ui/SegmentedControl.vue";
import type { SegmentOption } from "../../components/ui/types";
import { formatBytes, formatPercent, toPercent } from "../../core/format";
import DiskList from "./components/DiskList.vue";
import MemoryPanel from "./components/MemoryPanel.vue";
import ProcessTable from "./components/ProcessTable.vue";
import { REFRESH_INTERVAL_MS, useSystemSnapshot } from "./useSystemSnapshot";

type Resource = "cpu" | "memory";

const RESOURCE_OPTIONS: readonly SegmentOption<Resource>[] = [
  { value: "cpu", label: "İşlemci" },
  { value: "memory", label: "Bellek" },
];

const resource = ref<Resource>("cpu");
const { snapshot, error, reload } = useSystemSnapshot();

const refreshSeconds = REFRESH_INTERVAL_MS / 1000;

/** Her yeni veride artar; canlılık noktasının animasyonunu yeniden başlatır. */
const updateCount = ref(0);
watch(snapshot, () => updateCount.value++);

const memoryPercent = computed(() =>
  snapshot.value
    ? toPercent(snapshot.value.memory.usedBytes, snapshot.value.memory.totalBytes)
    : 0,
);
</script>

<template>
  <div class="overview">
    <header class="overview__header">
      <h1 class="overview__title">Genel bakış</h1>
      <p class="overview__live">
        <span :key="updateCount" class="overview__pulse" aria-hidden="true"></span>
        Canlı · {{ refreshSeconds }} saniyede bir güncellenir
      </p>
    </header>

    <div v-if="error && !snapshot" class="notice" role="alert">
      <p>{{ error }}</p>
      <BaseButton @click="reload">Tekrar dene</BaseButton>
    </div>

    <template v-else>
      <section class="metrics" aria-label="Özet">
        <MetricCard
          label="İşlemci"
          :value="snapshot ? formatPercent(snapshot.cpu.usagePercent) : '–'"
          :detail="snapshot ? `${snapshot.cpu.logicalCores} mantıksal çekirdek` : undefined"
        >
          <MeterBar :value="snapshot?.cpu.usagePercent ?? 0" label="İşlemci kullanımı" />
        </MetricCard>

        <MetricCard
          label="Bellek"
          :value="snapshot ? formatPercent(memoryPercent) : '–'"
          :detail="
            snapshot
              ? `${formatBytes(snapshot.memory.usedBytes)} / ${formatBytes(snapshot.memory.totalBytes)}`
              : undefined
          "
        >
          <MeterBar :value="memoryPercent" label="Bellek kullanımı" />
        </MetricCard>
      </section>

      <section class="block" aria-labelledby="disks-title">
        <h2 id="disks-title" class="block__title">Diskler</h2>
        <DiskList v-if="snapshot" :disks="snapshot.disks" />
      </section>

      <section class="block" aria-labelledby="processes-title">
        <div class="block__head">
          <h2 id="processes-title" class="block__title">En çok kaynak kullananlar</h2>
          <SegmentedControl v-model="resource" :options="RESOURCE_OPTIONS" label="Kaynak" />
        </div>
        <MemoryPanel v-if="resource === 'memory'" />
        <div v-else class="panel">
          <ProcessTable v-if="snapshot" :processes="snapshot.topProcesses" />
        </div>
      </section>
    </template>
  </div>
</template>

<style scoped>
.overview {
  display: flex;
  flex-direction: column;
  gap: var(--space-6);
  max-width: 60rem;
}

.overview__header {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
}

.overview__title {
  font-size: var(--text-xl);
}

.overview__live {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}

/*
 * Canlılık göstergesi: her yeni veride bir kez "nefes alır", sonra durur.
 * Sonsuz animasyon kullanılmaz; aksi halde pencere boştayken bile her kare çizilirdi.
 */
.overview__pulse {
  width: 0.5rem;
  height: 0.5rem;
  border-radius: 50%;
  background: var(--color-success);
  animation: breathe var(--dur-slow) var(--ease-out);
}

@keyframes breathe {
  from {
    transform: scale(1.6);
    opacity: 0.4;
  }
}

.metrics {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(14rem, 1fr));
  gap: var(--space-4);
}

.block {
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
}

.block__head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-4);
}

.block__title {
  font-size: var(--text-md);
}

.panel {
  border: 1px solid var(--color-line);
  border-radius: var(--radius-lg);
  background: var(--color-surface);
  overflow: hidden;
}

.notice {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-4);
  padding: var(--space-4) var(--space-5);
  border-radius: var(--radius-lg);
  background: var(--color-danger-soft);
  color: var(--color-danger);
}
</style>
