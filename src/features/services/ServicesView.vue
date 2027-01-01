<script setup lang="ts">
import { computed } from "vue";
import BaseButton from "../../components/ui/BaseButton.vue";
import ConfirmDialog from "../../components/ui/ConfirmDialog.vue";
import { formatCount } from "../../core/format";
import ServiceGroupPanel from "./components/ServiceGroupPanel.vue";
import ServiceResults from "./components/ServiceResults.vue";
import ServiceRow from "./components/ServiceRow.vue";
import { SERVICE_OUTCOME_TEXT, START_TYPE_TEXT } from "./types";
import { useServices } from "./useServices";

const {
  services,
  groups,
  searching,
  loading,
  error,
  query,
  selected,
  plan,
  preparing,
  withRestorePoint,
  restoreNotice,
  phase,
  busy,
  results,
  reload,
  toggle,
  requestChange,
  confirmChange,
  cancelChange,
  dismissResults,
} = useServices();

const summaryDetail = computed(() => {
  if (loading.value && services.value.length === 0) return "Liste okunuyor…";
  if (selected.value.length > 0) {
    return "Yeniden başlatınca etkili olur; şimdi hiçbir servis durdurulmaz.";
  }
  return services.value.some((service) => service.group === "recommended" && service.changeTo)
    ? "Listeden servis seç."
    : "Önerilen servislerin hepsi zaten uygun türde.";
});

const confirmLabel = computed(() => {
  if (phase.value === "restorePoint") return "Geri yükleme noktası oluşturuluyor…";
  if (phase.value === "applying") return "Yönetici izni bekleniyor…";
  return plan.value?.items.length ? "Uygula" : "Tamam";
});
</script>

<template>
  <div class="services">
    <header class="services__header">
      <div>
        <h1 class="services__title">Servisler</h1>
        <p class="services__lead">
          Windows'un arka planda çalıştırdığı programlar. Pırıl sadece açılışta kendiliğinden
          başlayıp başlamayacaklarını değiştirir; Geçmiş ekranından geri alınabilir.
        </p>
      </div>
      <BaseButton variant="ghost" :disabled="loading || busy" @click="reload">Yenile</BaseButton>
    </header>

    <p v-if="error" class="notice notice--error" role="alert">{{ error }}</p>

    <ServiceResults v-if="results" :results="results" @dismiss="dismissResults" />

    <section class="summary" aria-live="polite">
      <div>
        <p class="summary__label">Seçilenler</p>
        <p class="summary__value num">{{ formatCount(selected.length) }} servis</p>
        <p class="summary__detail">{{ summaryDetail }}</p>
      </div>
      <BaseButton
        variant="primary"
        :disabled="loading || busy || preparing || selected.length === 0"
        @click="requestChange"
      >
        {{ preparing ? "Hazırlanıyor…" : "Uygula" }}
      </BaseButton>
    </section>

    <label class="search">
      <span class="search__label">Ara</span>
      <input
        v-model="query"
        class="search__input"
        type="search"
        placeholder="Ad ya da açıklama"
        autocomplete="off"
        spellcheck="false"
      />
    </label>

    <p v-if="loading && services.length === 0" class="services__empty">Servisler okunuyor…</p>
    <p v-else-if="!loading && groups.length === 0 && !error" class="services__empty">
      {{ searching ? "Aramaya uyan servis yok." : "Listelenecek servis bulunamadı." }}
    </p>

    <ServiceGroupPanel
      v-for="entry in groups"
      :key="entry.group"
      :group="entry.group"
      :count="entry.services.length"
      :changeable="entry.changeable"
      :searching="searching"
    >
      <ServiceRow
        v-for="service in entry.services"
        :key="service.name"
        :service="service"
        :checked="selected.includes(service.name)"
        :disabled="busy"
        @toggle="toggle(service)"
      />
    </ServiceGroupPanel>

    <ConfirmDialog
      :open="plan !== null"
      :busy="busy"
      :title="
        plan && plan.items.length > 0
          ? `${plan.items.length} servisin başlangıç türü değişsin mi?`
          : 'Değiştirilecek servis kalmadı'
      "
      :confirm-label="confirmLabel"
      @confirm="confirmChange"
      @cancel="cancelChange"
    >
      <template v-if="plan">
        <ul v-if="plan.items.length" class="plan">
          <li v-for="item in plan.items" :key="item.name">
            <span>{{ item.displayName }}</span>
            <span class="plan__change">
              {{ START_TYPE_TEXT[item.from] }} → {{ START_TYPE_TEXT[item.to] }}
            </span>
          </li>
        </ul>
        <p v-if="plan.items.some((item) => item.publisher === 'thirdParty')" class="plan__warn">
          Bazıları başka programlara ait. O programların güncellemesi ya da arka plan özellikleri,
          programı açana kadar çalışmayabilir.
        </p>

        <ul v-if="plan.rejected.length" class="plan plan--muted">
          <li v-for="item in plan.rejected" :key="item.name">
            <span>{{ item.displayName }}</span>
            <span>{{ SERVICE_OUTCOME_TEXT[item.outcome] }}</span>
          </li>
        </ul>

        <label v-if="plan.items.length" class="restore">
          <input
            v-model="withRestorePoint"
            class="restore__check"
            type="checkbox"
            :disabled="busy"
          />
          <span>
            Önce geri yükleme noktası oluştur
            <span class="restore__hint">
              Ek güvence. Windows bu durumda iki kez yönetici izni ister: biri nokta, biri
              servisler için.
            </span>
          </span>
        </label>

        <p v-if="restoreNotice" class="notice notice--error" role="alert">{{ restoreNotice }}</p>

        <p v-if="plan.items.length" class="plan__note">
          Windows yönetici izni isteyecek. Çalışan servisler durdurulmaz; değişiklik yeniden
          başlatınca etkili olur ve Geçmiş ekranından geri alınabilir.
        </p>
      </template>
    </ConfirmDialog>
  </div>
</template>

<style scoped>
.services {
  display: flex;
  flex-direction: column;
  gap: var(--space-4);
  max-width: 60rem;
  animation: services-in var(--dur-slow) var(--ease-out);
}

@keyframes services-in {
  from {
    opacity: 0;
  }
}

.services__header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: var(--space-4);
}

.services__title {
  font-size: var(--text-xl);
}

.services__lead {
  max-width: 40rem;
  margin-top: var(--space-2);
  color: var(--color-text-muted);
}

.services__empty {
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

.search {
  display: flex;
  align-items: center;
  gap: var(--space-3);
}

.search__label {
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}

.search__input {
  flex: 1;
  max-width: 24rem;
  padding: var(--space-2) var(--space-3);
  border: 1px solid var(--color-line);
  border-radius: var(--radius);
  background: var(--color-surface);
  color: var(--color-text);
  font: inherit;
}

.search__input:focus-visible {
  outline: 2px solid var(--color-accent);
  outline-offset: 1px;
}

.notice {
  padding: var(--space-3) var(--space-4);
  border-radius: var(--radius);
}

.notice--error {
  background: var(--color-danger-soft);
  color: var(--color-danger);
}

.plan {
  display: flex;
  flex-direction: column;
  gap: var(--space-1);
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

.plan li {
  display: flex;
  justify-content: space-between;
  gap: var(--space-3);
}

.plan__change {
  flex-shrink: 0;
  color: var(--color-text-muted);
}

.plan--muted {
  color: var(--color-text-muted);
}

.plan__warn {
  font-size: var(--text-sm);
}

.plan__note {
  font-size: var(--text-sm);
}

.restore {
  display: flex;
  align-items: flex-start;
  gap: var(--space-3);
  color: var(--color-text);
  cursor: pointer;
}

.restore__check {
  width: 1rem;
  height: 1rem;
  margin: 0.2rem 0 0;
  accent-color: var(--color-accent-strong);
}

.restore__hint {
  display: block;
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}
</style>
