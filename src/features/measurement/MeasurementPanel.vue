<script setup lang="ts">
import BaseButton from "../../components/ui/BaseButton.vue";
import ConfirmDialog from "../../components/ui/ConfirmDialog.vue";
import { formatCount } from "../../core/format";
import ComparisonTable from "./components/ComparisonTable.vue";
import { STAGE_TEXT } from "./types";
import { useMeasurement } from "./useMeasurement";

const {
  report,
  measuring,
  error,
  stage,
  timingWarning,
  confirmingReset,
  requestBefore,
  measureAfter,
  confirmReset,
  cancelReset,
} = useMeasurement();
</script>

<template>
  <div class="measurement">
    <header>
      <h1 class="measurement__title">Ölçüm</h1>
      <p class="measurement__lead">
        Yaptığın değişiklik bilgisayarı gerçekten hızlandırdı mı? Öncesini ve sonrasını ölç, yan
        yana gör. Ölçüm hiçbir şeyi değiştirmez; sonuçlar yalnızca bu bilgisayarda kalır.
      </p>
    </header>

    <p v-if="error" class="notice notice--error" role="alert">{{ error }}</p>

    <template v-if="report && stage">
      <section class="card" aria-labelledby="stage-title" aria-live="polite">
        <div>
          <h2 id="stage-title" class="card__title">
            {{ measuring ? "Ölçülüyor…" : STAGE_TEXT[stage].title }}
          </h2>
          <p class="card__lead">
            {{
              measuring
                ? "Yaklaşık 30 saniye sürer. Doğru sonuç için bu sırada bilgisayarı kullanma."
                : STAGE_TEXT[stage].lead
            }}
          </p>
        </div>
        <div class="card__actions">
          <BaseButton
            v-if="stage === 'empty'"
            variant="primary"
            :disabled="measuring !== null"
            @click="requestBefore"
          >
            Öncesini ölç
          </BaseButton>
          <template v-else>
            <BaseButton variant="ghost" :disabled="measuring !== null" @click="requestBefore">
              Baştan başla
            </BaseButton>
            <BaseButton
              :variant="stage === 'ready' ? 'primary' : 'secondary'"
              :disabled="measuring !== null || report.afterBlock !== null"
              @click="measureAfter"
            >
              {{ stage === "done" ? "Sonrasını yeniden ölç" : "Sonrasını ölç" }}
            </BaseButton>
          </template>
        </div>
      </section>

      <p v-if="report.afterBlock === 'fullRestartNeeded'" class="notice notice--warning">
        Bilgisayar kapatılıp açılmış ama Windows sıfırdan başlamamış (Hızlı Başlatma ya da hazırda
        bekletme). Başlat menüsünden “Yeniden başlat”ı seç.
      </p>
      <p v-else-if="stage === 'done' && report.afterBlock" class="notice notice--info">
        Son ölçümden sonra yeni bir değişiklik yapıldı. Sonrasını yeniden ölçmek için bilgisayarı
        yeniden başlat.
      </p>
      <p v-else-if="timingWarning && !measuring" class="notice notice--warning">
        {{ timingWarning }}
      </p>

      <p
        v-if="stage === 'empty' && report.missingBeforeBoots > 0 && !measuring"
        class="notice notice--info num"
      >
        Açılış süresini karşılaştırabilmek için bilgisayarın son değişiklikten sonra
        {{ formatCount(report.missingBeforeBoots) }} kez daha yeniden başlatılmış olması gerekir.
        Şimdi ölçersen diğer değerler yine kaydedilir.
      </p>

      <template v-if="report.before">
        <ComparisonTable :report="report" />
        <p class="measurement__note">
          Açılış süresi, son değişiklikten sonraki en fazla 5 açılışın ortancasıdır; şifre
          beklenen süre sayılmaz. Fark, değerlerin kendiliğinden oynadığı aralıktan küçükse
          “belirgin değişiklik yok” yazar.
        </p>
      </template>
    </template>

    <ConfirmDialog
      :open="confirmingReset"
      title="Eski karşılaştırma silinsin mi?"
      confirm-label="Sil ve ölç"
      @confirm="confirmReset"
      @cancel="cancelReset"
    >
      <p>
        Yeni “önce” ölçümü, kayıtlı karşılaştırmanın yerine geçer. Bilgisayarındaki ayarlar ve
        değişiklik geçmişi etkilenmez.
      </p>
    </ConfirmDialog>
  </div>
</template>

<style scoped>
.measurement {
  display: flex;
  flex-direction: column;
  gap: var(--space-4);
  max-width: 60rem;
  animation: measurement-in var(--dur-slow) var(--ease-out);
}

@keyframes measurement-in {
  from {
    opacity: 0;
  }
}

.measurement__title {
  font-size: var(--text-xl);
}

.measurement__lead {
  max-width: 40rem;
  margin-top: var(--space-2);
  color: var(--color-text-muted);
}

.measurement__note {
  max-width: 44rem;
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}

.card {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-5);
  padding: var(--space-5);
  border: 1px solid var(--color-line);
  border-radius: var(--radius-lg);
  background: var(--color-surface);
}

.card__title {
  font-size: var(--text-lg);
}

.card__lead {
  max-width: 34rem;
  margin-top: var(--space-2);
  color: var(--color-text-muted);
}

.card__actions {
  display: flex;
  flex-shrink: 0;
  gap: var(--space-2);
}

.notice {
  padding: var(--space-3) var(--space-4);
  border-radius: var(--radius);
}

.notice--error {
  background: var(--color-danger-soft);
  color: var(--color-danger);
}

.notice--warning {
  background: var(--color-warning-soft);
  color: var(--color-warning);
}

.notice--info {
  background: var(--color-surface-sunken);
}
</style>
