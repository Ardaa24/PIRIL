<script setup lang="ts">
import BaseButton from "../../components/ui/BaseButton.vue";
import ConfirmDialog from "../../components/ui/ConfirmDialog.vue";
import { formatBytes, formatCount } from "../../core/format";
import CleanupInspecting from "./components/CleanupInspecting.vue";
import CleanupRow from "./components/CleanupRow.vue";
import { TARGET_TEXT } from "./types";
import { useCleanup } from "./useCleanup";

const {
  categories,
  scanning,
  inspecting,
  steps,
  error,
  selected,
  selectedCategories,
  selectedBytes,
  selectedFiles,
  confirming,
  cleaning,
  lastOutcome,
  isCleanable,
  scan,
  toggle,
  requestClean,
  confirmClean,
  cancelClean,
} = useCleanup();
</script>

<template>
  <CleanupInspecting v-if="inspecting" :steps="steps" />

  <div v-else class="cleanup">
    <header class="cleanup__header">
      <div>
        <h1 class="cleanup__title">Temizlik</h1>
        <p class="cleanup__lead">
          Windows'un ve uygulamaların geride bıraktığı geçici dosyalar. Sadece 24 saatten eski
          dosyalar silinir; kullanımda olanlara dokunulmaz.
        </p>
      </div>
      <BaseButton variant="ghost" :disabled="scanning || cleaning" @click="scan()">
        Yeniden tara
      </BaseButton>
    </header>

    <p v-if="error" class="notice notice--error" role="alert">{{ error }}</p>

    <p v-if="lastOutcome" class="notice notice--success num" role="status">
      <template v-if="lastOutcome.deletedFiles > 0">
        {{ formatBytes(lastOutcome.freedBytes) }} boşaltıldı ·
        {{ formatCount(lastOutcome.deletedFiles) }} dosya silindi.
      </template>
      <template v-else>Silinecek dosya kalmamıştı.</template>
      <template v-if="lastOutcome.skippedFiles > 0">
        {{ formatCount(lastOutcome.skippedFiles) }} dosya kullanımda olduğu için atlandı.
      </template>
    </p>

    <section class="summary" aria-live="polite">
      <div>
        <p class="summary__label">Seçilenler</p>
        <p class="summary__value num">
          {{ scanning ? "Güncelleniyor…" : formatBytes(selectedBytes) }}
        </p>
        <p class="summary__detail num">
          {{ scanning ? "Kalanlar yeniden sayılıyor." : `${formatCount(selectedFiles)} dosya` }}
        </p>
      </div>
      <BaseButton
        variant="primary"
        :disabled="scanning || cleaning || selectedFiles === 0"
        @click="requestClean"
      >
        Temizle
      </BaseButton>
    </section>

    <ul v-if="categories.length" class="panel">
      <CleanupRow
        v-for="category in categories"
        :key="category.target"
        :category="category"
        :checked="selected.includes(category.target)"
        :disabled="!isCleanable(category) || cleaning"
        @toggle="toggle(category.target)"
      />
    </ul>

    <ConfirmDialog
      :open="confirming"
      :busy="cleaning"
      title="Seçilen geçici dosyalar silinsin mi?"
      :confirm-label="cleaning ? 'Siliniyor…' : 'Sil'"
      confirm-variant="danger"
      @confirm="confirmClean"
      @cancel="cancelClean"
    >
      <ul class="plan num">
        <li v-for="category in selectedCategories" :key="category.target">
          <span>{{ TARGET_TEXT[category.target].label }}</span>
          <span>{{ formatBytes(category.totalBytes) }}</span>
        </li>
      </ul>
      <p>
        Dosyalar Geri Dönüşüm Kutusu'na gitmez, kalıcı olarak silinir. Bunlar geçici
        dosyalardır; uygulamalar gerekirse yeniden oluşturur.
      </p>
      <p class="plan__note">Bu işlem, Pırıl'ın değişiklik kaydına yazılır.</p>
    </ConfirmDialog>
  </div>
</template>

<style scoped>
.cleanup {
  display: flex;
  flex-direction: column;
  gap: var(--space-4);
  max-width: 60rem;
  animation: cleanup-in var(--dur-slow) var(--ease-out);
}

@keyframes cleanup-in {
  from {
    opacity: 0;
  }
}

.cleanup__header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: var(--space-4);
}

.cleanup__title {
  font-size: var(--text-xl);
}

.cleanup__lead {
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

.notice--success {
  background: var(--color-success-soft);
  color: var(--color-success);
}

.plan {
  display: flex;
  flex-direction: column;
  gap: var(--space-1);
  margin: 0;
  padding: var(--space-3);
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

.plan__note {
  font-size: var(--text-sm);
}
</style>
