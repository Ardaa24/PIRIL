<script setup lang="ts">
import { computed } from "vue";
import BaseButton from "../../components/ui/BaseButton.vue";
import ConfirmDialog from "../../components/ui/ConfirmDialog.vue";
import { formatBytes, formatCount } from "../../core/format";
import AppRow from "./components/AppRow.vue";
import RemovalResults from "./components/RemovalResults.vue";
import { GROUP_TEXT, OUTCOME_TEXT } from "./types";
import { useApps } from "./useApps";

const {
  apps,
  groups,
  loading,
  error,
  query,
  selected,
  selectedBytes,
  plan,
  preparing,
  withRestorePoint,
  restoreNotice,
  phase,
  busy,
  results,
  isRemovable,
  reload,
  toggle,
  requestRemove,
  confirmRemove,
  cancelRemove,
  dismissResults,
} = useApps();

const confirmLabel = computed(() => {
  if (phase.value === "restorePoint") return "Geri yükleme noktası oluşturuluyor…";
  if (phase.value === "removing") return "Kaldırılıyor…";
  return "Kaldır";
});

const planBytes = computed(
  () => plan.value?.items.reduce((sum, item) => sum + (item.sizeBytes ?? 0), 0) ?? 0,
);
</script>

<template>
  <div class="apps">
    <header class="apps__header">
      <div>
        <h1 class="apps__title">Uygulamalar</h1>
        <p class="apps__lead">
          Windows ve bilgisayar üreticisiyle hazır gelen Store uygulamaları. Kaldırma sadece senin
          kullanıcın için yapılır ve Geçmiş ekranından geri alınabilir.
        </p>
      </div>
      <BaseButton variant="ghost" :disabled="loading || busy" @click="reload">Yenile</BaseButton>
    </header>

    <p v-if="error" class="notice notice--error" role="alert">{{ error }}</p>

    <RemovalResults v-if="results" :results="results" @dismiss="dismissResults" />

    <section class="summary" aria-live="polite">
      <div>
        <p class="summary__label">Seçilenler</p>
        <p class="summary__value num">{{ formatCount(selected.length) }} uygulama</p>
        <p class="summary__detail num">
          {{ loading ? "Liste okunuyor…" : `Kurulum klasörlerinde ${formatBytes(selectedBytes)}` }}
        </p>
      </div>
      <BaseButton
        variant="primary"
        :disabled="loading || busy || preparing || selected.length === 0"
        @click="requestRemove"
      >
        {{ preparing ? "Hazırlanıyor…" : "Kaldır" }}
      </BaseButton>
    </section>

    <label class="search">
      <span class="search__label">Ara</span>
      <input
        v-model="query"
        class="search__input"
        type="search"
        placeholder="Ad ya da yayıncı"
        autocomplete="off"
        spellcheck="false"
      />
    </label>

    <p v-if="loading && apps.length === 0" class="apps__empty">Uygulamalar okunuyor…</p>
    <p v-else-if="!loading && groups.length === 0 && !error" class="apps__empty">
      {{ query ? "Aramaya uyan uygulama yok." : "Listelenecek hazır uygulama bulunamadı." }}
    </p>

    <section
      v-for="entry in groups"
      :key="entry.group"
      class="group"
      :aria-labelledby="`group-${entry.group}`"
    >
      <div class="group__header">
        <h2 :id="`group-${entry.group}`" class="group__title">
          {{ GROUP_TEXT[entry.group].title }}
          <span class="group__count num">{{ formatCount(entry.apps.length) }}</span>
        </h2>
        <p class="group__lead">{{ GROUP_TEXT[entry.group].lead }}</p>
      </div>
      <ul class="panel">
        <AppRow
          v-for="app in entry.apps"
          :key="app.familyName"
          :app="app"
          :checked="selected.includes(app.familyName)"
          :disabled="!isRemovable(app) || busy"
          @toggle="toggle(app)"
        />
      </ul>
    </section>

    <ConfirmDialog
      :open="plan !== null"
      :busy="busy"
      :title="
        plan && plan.items.length > 0
          ? `${plan.items.length} uygulama kaldırılsın mı?`
          : 'Kaldırılacak uygulama kalmadı'
      "
      :confirm-label="confirmLabel"
      confirm-variant="danger"
      @confirm="confirmRemove"
      @cancel="cancelRemove"
    >
      <template v-if="plan">
        <ul v-if="plan.items.length" class="plan num">
          <li v-for="item in plan.items" :key="item.familyName">
            <span>{{ item.displayName }}</span>
            <span>{{ item.sizeBytes !== null ? formatBytes(item.sizeBytes) : "—" }}</span>
          </li>
        </ul>
        <p v-if="plan.items.length" class="num">
          Toplam {{ formatBytes(planBytes) }}. Uygulamalar sadece senin kullanıcın için kaldırılır;
          diğer kullanıcılar etkilenmez. Açık olanlar kapatılır.
        </p>
        <p v-if="plan.items.some((item) => !item.fromStore)" class="plan__warn">
          Bazıları Microsoft Store'dan gelmemiş. Dosyaları bilgisayardan silinirse Store'dan
          yeniden kurulamayabilir.
        </p>

        <ul v-if="plan.rejected.length" class="plan plan--muted">
          <li v-for="item in plan.rejected" :key="item.familyName">
            <span>{{ item.displayName }}</span>
            <span>{{ OUTCOME_TEXT[item.outcome] }}</span>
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
              Yönetici izni ister. Store uygulamalarını her zaman geri getirmez; asıl güvence
              Geçmiş ekranındaki Geri Al'dır.
            </span>
          </span>
        </label>

        <p v-if="restoreNotice" class="notice notice--error" role="alert">{{ restoreNotice }}</p>

        <p class="plan__note">
          Her uygulama, kaldırılmadan önce Pırıl'ın değişiklik kaydına yazılır ve Geçmiş
          ekranından geri alınabilir.
        </p>
      </template>
    </ConfirmDialog>
  </div>
</template>

<style scoped>
.apps {
  display: flex;
  flex-direction: column;
  gap: var(--space-4);
  max-width: 60rem;
  animation: apps-in var(--dur-slow) var(--ease-out);
}

@keyframes apps-in {
  from {
    opacity: 0;
  }
}

.apps__header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: var(--space-4);
}

.apps__title {
  font-size: var(--text-xl);
}

.apps__lead {
  max-width: 40rem;
  margin-top: var(--space-2);
  color: var(--color-text-muted);
}

.apps__empty {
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

.group {
  display: flex;
  flex-direction: column;
  gap: var(--space-2);
}

.group__title {
  display: flex;
  align-items: baseline;
  gap: var(--space-2);
  font-size: var(--text-md);
}

.group__count {
  color: var(--color-text-subtle);
  font-size: var(--text-sm);
  font-weight: var(--weight-regular);
}

.group__lead {
  color: var(--color-text-muted);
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
