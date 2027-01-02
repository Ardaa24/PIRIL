<script setup lang="ts">
import { computed } from "vue";
import { DEBLOAT_OUTCOME_TEXT, type DebloatPlan } from "../types";

/** Onay penceresinde: tam olarak neyin kapatılacağı, Windows'taki yeriyle. */
const props = defineProps<{ plan: DebloatPlan }>();

const hasFeatures = computed(() => props.plan.items.some((item) => item.group === "features"));
const hasEdge = computed(() => props.plan.items.some((item) => item.group === "background"));
const needsAdmin = computed(() => props.plan.items.some((item) => item.group !== "suggestions"));
const losesData = computed(() => props.plan.items.some((item) => item.reversibility === "dataLost"));
</script>

<template>
  <ul v-if="plan.items.length" class="plan">
    <li v-for="item in plan.items" :key="item.id" class="plan__item">
      <span>{{ item.name }}</span>
      <span class="plan__location">{{ item.location }}</span>
      <span v-if="item.values.length" class="plan__location">
        {{ item.values.map((value) => `${value.name} → ${value.after ?? "silinir"}`).join(", ") }}
      </span>
    </li>
  </ul>

  <p v-if="losesData" class="plan__warn">
    Recall'un kayıtlı anlık görüntüleri silinebilir. Silinenler Geri Al ile geri gelmez.
  </p>

  <p v-if="hasEdge" class="plan__side-effect">
    Edge'deki ilgili ayarlar kilitlenir ve “kuruluşunuz tarafından yönetiliyor” yazısı çıkabilir.
    En geç bilgisayar yeniden başlayınca etkili olur. Geri Al bunların hepsini kaldırır.
  </p>

  <ul v-if="plan.rejected.length" class="plan plan--muted">
    <li v-for="item in plan.rejected" :key="item.id" class="plan__rejected">
      <span>{{ item.name }}</span>
      <span>{{ DEBLOAT_OUTCOME_TEXT[item.outcome] }}</span>
    </li>
  </ul>

  <p v-if="plan.items.length" class="plan__note">
    <template v-if="needsAdmin">Windows yönetici izni isteyecek. </template>
    <template v-if="hasFeatures">
      Özellikleri kapatmak birkaç dakika sürebilir ve tamamlanması için yeniden başlatma
      gerekebilir; Pırıl bilgisayarı kendisi yeniden başlatmaz.
    </template>
    Her değişiklik önce kayda yazılır ve Geçmiş ekranından geri alınabilir.
  </p>
</template>

<style scoped>
.plan {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
  max-height: 14rem;
  margin: 0;
  padding: var(--space-3);
  overflow-y: auto;
  list-style: none;
  border-radius: var(--radius);
  background: var(--color-surface-sunken);
  color: var(--color-text);
  font-size: var(--text-sm);
}

.plan--muted {
  color: var(--color-text-muted);
}

.plan__item {
  display: flex;
  flex-direction: column;
}

.plan__location {
  color: var(--color-text-muted);
  font-family: var(--font-mono);
  font-size: var(--text-xs);
  overflow-wrap: anywhere;
}

.plan__rejected {
  display: flex;
  justify-content: space-between;
  gap: var(--space-3);
}

.plan__warn {
  color: var(--color-danger);
  font-size: var(--text-sm);
}

.plan__side-effect,
.plan__note {
  font-size: var(--text-sm);
}
</style>
