<script setup lang="ts">
import { computed, ref } from "vue";
import { goToSection } from "../../../app/navigation";
import BaseButton from "../../../components/ui/BaseButton.vue";
import { formatBytes, formatCount } from "../../../core/format";
import { useMemoryReport } from "../useMemoryReport";

/** RAM'i hangi programların kullandığı. Sadece gösterir; hiçbir programı kapatmaz. */
const SHORT_LIST_LENGTH = 8;

const { report, error, reload } = useMemoryReport();
const expanded = ref(false);

const programs = computed(
  () => report.value?.groups.filter((group) => group.kind === "program") ?? [],
);
const shown = computed(() =>
  expanded.value ? programs.value : programs.value.slice(0, SHORT_LIST_LENGTH),
);
const compressedBytes = computed(
  () => report.value?.groups.find((group) => group.kind === "compressed")?.privateBytes ?? 0,
);
/** Kullanılan RAM'in hiçbir programa yazılamayan kısmı. */
const unassignedBytes = computed(() => {
  if (!report.value) return 0;
  const assigned = report.value.groups.reduce((sum, group) => sum + group.privateBytes, 0);
  return Math.max(0, report.value.memory.usedBytes - assigned);
});
</script>

<template>
  <div class="memory">
    <div v-if="error" class="memory__error" role="alert">
      <p>{{ error }}</p>
      <BaseButton @click="reload">Tekrar dene</BaseButton>
    </div>
    <p v-else-if="!report" class="memory__hint">Bellek kullanımı okunuyor…</p>

    <template v-if="report">
      <p class="memory__hint">
        Her programın yalnızca kendine ait ve şu an RAM'de duran belleği. Programların ortak
        kullandığı bellek burada sayılmaz.
      </p>
      <div class="panel">
        <table class="table">
          <thead>
            <tr>
              <th scope="col">Program</th>
              <th scope="col" class="table__num" aria-sort="descending">Bellek</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="group in shown" :key="group.name">
              <td class="table__name">
                {{ group.name }}
                <span v-if="group.processCount > 1" class="table__count num">
                  ×{{ group.processCount }}
                </span>
              </td>
              <td class="table__num num">{{ formatBytes(group.privateBytes) }}</td>
            </tr>
          </tbody>
        </table>
      </div>
      <div v-if="programs.length > SHORT_LIST_LENGTH">
        <BaseButton variant="ghost" :aria-expanded="expanded" @click="expanded = !expanded">
          {{ expanded ? "Daha az göster" : `Tümünü göster (${formatCount(programs.length)})` }}
        </BaseButton>
      </div>

      <dl class="rest">
        <div v-if="compressedBytes > 0" class="rest__row">
          <dt>Sıkıştırılmış bellek</dt>
          <dd class="rest__value num">{{ formatBytes(compressedBytes) }}</dd>
          <dd class="rest__text">
            Programların az kullanılan belleği. Windows yer kazanmak için sıkıştırıp saklar.
          </dd>
        </div>
        <div class="rest__row">
          <dt>Programlara yazılamayan</dt>
          <dd class="rest__value num">{{ formatBytes(unassignedBytes) }}</dd>
          <dd class="rest__text">
            Programların ortak kullandığı bellek, Windows çekirdeği ve sürücüler gibi.
          </dd>
        </div>
      </dl>

      <div class="tip">
        <p>
          RAM'i boşaltmanın güvenli yolu, kullanmadığın programı kapatmak ve Windows ile birlikte
          açılmasını önlemektir.
        </p>
        <BaseButton @click="goToSection('startup')">Başlangıç'a git</BaseButton>
      </div>
    </template>
  </div>
</template>

<style scoped>
.memory {
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
}

.memory__hint {
  max-width: 42rem;
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}

.memory__error,
.tip {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-4);
  padding: var(--space-4) var(--space-5);
  border-radius: var(--radius-lg);
}

.memory__error {
  background: var(--color-danger-soft);
  color: var(--color-danger);
}

.tip {
  background: var(--color-surface-sunken);
  font-size: var(--text-sm);
}

.panel {
  border: 1px solid var(--color-line);
  border-radius: var(--radius-lg);
  background: var(--color-surface);
  overflow: hidden;
}

.rest {
  display: flex;
  flex-direction: column;
  gap: var(--space-3);
  margin: 0;
  padding: 0 var(--space-3);
  font-size: var(--text-sm);
}

.rest__row {
  display: grid;
  grid-template-columns: 1fr auto;
  column-gap: var(--space-4);
}

.rest__row dd {
  margin: 0;
}

.rest__value {
  text-align: right;
}

.rest__text {
  grid-column: 1;
  color: var(--color-text-muted);
}
</style>
<style scoped src="./table.css"></style>
