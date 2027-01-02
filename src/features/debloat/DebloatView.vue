<script setup lang="ts">
import { computed } from "vue";
import BaseButton from "../../components/ui/BaseButton.vue";
import ConfirmDialog from "../../components/ui/ConfirmDialog.vue";
import { formatCount } from "../../core/format";
import RestorePointChoice from "../restore-point/RestorePointChoice.vue";
import DebloatPlanDetails from "./components/DebloatPlanDetails.vue";
import DebloatResults from "./components/DebloatResults.vue";
import DebloatRow from "./components/DebloatRow.vue";
import GuideCard from "./components/GuideCard.vue";
import OneDriveGuide from "./components/OneDriveGuide.vue";
import { GROUP_TEXT } from "./types";
import { useDebloat } from "./useDebloat";

const {
  groups,
  selected,
  waitingRestart,
  error,
  plan,
  preparing,
  withRestorePoint,
  restoreNotice,
  phase,
  busy,
  loading,
  results,
  canTurnOff,
  loadGroup,
  reload,
  toggle,
  requestChange,
  confirmChange,
  cancelChange,
  dismissResults,
} = useDebloat();

const confirmLabel = computed(() => {
  if (phase.value === "restorePoint") return "Geri yükleme noktası oluşturuluyor…";
  if (phase.value === "applying") return "Kapatılıyor…";
  return plan.value?.items.length ? "Seçilenleri kapat" : "Tamam";
});
</script>

<template>
  <div class="debloat">
    <header class="debloat__header">
      <div>
        <h1 class="debloat__title">Yalınlaştırma</h1>
        <p class="debloat__lead">
          Windows'un kullanmadığın önerileri, Edge'in arka planda çalışması, veri gönderen görevler ve
          ek özellikler. Defender, Windows Update, Güvenlik Duvarı ve Microsoft Store'a dokunulmaz.
        </p>
      </div>
      <BaseButton variant="ghost" :disabled="loading || busy" @click="reload">Yenile</BaseButton>
    </header>

    <p v-if="error" class="notice" role="alert">{{ error }}</p>

    <DebloatResults v-if="results" :results="results" @dismiss="dismissResults" />

    <section class="summary" aria-live="polite">
      <div>
        <p class="summary__label">Seçilenler</p>
        <p class="summary__value num">{{ formatCount(selected.length) }} öğe</p>
        <p class="summary__detail">
          {{
            selected.length > 0
              ? "Önce neyin değişeceğini göreceksin."
              : "Kullanmadıklarını listeden seç."
          }}
        </p>
      </div>
      <BaseButton
        variant="primary"
        :disabled="loading || busy || preparing || selected.length === 0"
        @click="requestChange"
      >
        {{ preparing ? "Hazırlanıyor…" : "Seçilenleri kapat" }}
      </BaseButton>
    </section>

    <section
      v-for="state in groups"
      :key="state.group"
      class="group"
      :aria-labelledby="`debloat-${state.group}`"
    >
      <h2 :id="`debloat-${state.group}`" class="group__title">
        {{ GROUP_TEXT[state.group].title }}
      </h2>
      <p class="group__lead">{{ GROUP_TEXT[state.group].lead }}</p>

      <p v-if="state.error" class="notice" role="alert">{{ state.error }}</p>
      <p v-else-if="state.incomplete" class="group__lead">
        Bazı öğeler okunamadı; liste eksik olabilir.
      </p>

      <ul v-if="state.items?.length" class="panel">
        <DebloatRow
          v-for="item in state.items"
          :key="item.id"
          :item="item"
          :checked="selected.includes(item.id)"
          :selectable="canTurnOff(item)"
          :waiting-restart="waitingRestart.includes(item.id)"
          :disabled="busy"
          @toggle="toggle(item)"
        />
      </ul>
      <p v-else-if="state.items && !state.incomplete" class="group__lead">
        Bu bilgisayarda kapatılacak bir şey yok.
      </p>
      <div v-else-if="state.group === 'features'">
        <BaseButton :disabled="state.loading || busy" @click="loadGroup(state.group)">
          {{ state.loading ? "Okunuyor…" : "Özellikleri göster" }}
        </BaseButton>
        <span class="group__hint">Windows bu listeyi birkaç saniyede hazırlar.</span>
      </div>
      <p v-else-if="state.loading" class="group__lead">Okunuyor…</p>
    </section>

    <section class="group" aria-labelledby="debloat-guides">
      <h2 id="debloat-guides" class="group__title">Ayarlar'dan senin yapacakların</h2>
      <p class="group__lead">
        Pırıl bunları kendisi değiştirmez; Windows'un ilgili sayfasını açar.
      </p>
      <GuideCard title="Widget'lar" page="taskbar" button-label="Görev çubuğu ayarlarını aç">
        <p>
          Hava durumu ve haber panelini kullanmıyorsan, açılan sayfada “Pencere öğeleri”
          (Widget'lar) seçeneğini kapat. Aynı yerden yeniden açabilirsin. Widget'ların arka
          plandaki işlemi buna rağmen çalışmayı sürdürebilir.
        </p>
      </GuideCard>
      <OneDriveGuide />
    </section>

    <ConfirmDialog
      :open="plan !== null"
      :busy="busy"
      :title="
        plan && plan.items.length > 0
          ? `${plan.items.length} öğe kapatılsın mı?`
          : 'Kapatılacak öğe kalmadı'
      "
      :confirm-label="confirmLabel"
      @confirm="confirmChange"
      @cancel="cancelChange"
    >
      <template v-if="plan">
        <DebloatPlanDetails :plan="plan" />
        <RestorePointChoice
          v-if="plan.items.length"
          v-model="withRestorePoint"
          :disabled="busy"
          :notice="restoreNotice"
        >
          Ek güvence. Bunun için Windows ayrıca yönetici izni ister.
        </RestorePointChoice>
      </template>
    </ConfirmDialog>
  </div>
</template>

<style scoped>
.debloat {
  display: flex;
  flex-direction: column;
  gap: var(--space-4);
  max-width: 60rem;
  animation: debloat-in var(--dur-slow) var(--ease-out);
}

@keyframes debloat-in {
  from {
    opacity: 0;
  }
}

.debloat__header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: var(--space-4);
}

.debloat__title {
  font-size: var(--text-xl);
}

.debloat__lead {
  max-width: 40rem;
  margin-top: var(--space-2);
  color: var(--color-text-muted);
}

.summary {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-4);
  padding: var(--space-5);
  border: 1px solid var(--color-line);
  border-radius: var(--radius-lg);
  background: var(--color-surface);
}

.summary__label,
.summary__detail {
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}

.summary__value {
  font-size: var(--text-2xl);
  font-weight: var(--weight-bold);
  letter-spacing: var(--tracking-tight);
  line-height: var(--leading-tight);
}

.group {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
  margin-top: var(--space-2);
}

.group__title {
  font-size: var(--text-md);
}

.group__lead {
  max-width: 44rem;
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}

.group__hint {
  margin-left: var(--space-3);
  color: var(--color-text-subtle);
  font-size: var(--text-sm);
}

.panel {
  margin: 0;
  padding: 0;
  list-style: none;
  border: 1px solid var(--color-line);
  border-radius: var(--radius-lg);
  background: var(--color-surface);
  overflow: hidden;
}

.notice {
  padding: var(--space-3) var(--space-4);
  border-radius: var(--radius);
  background: var(--color-danger-soft);
  color: var(--color-danger);
}
</style>
