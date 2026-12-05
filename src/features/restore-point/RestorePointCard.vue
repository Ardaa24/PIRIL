<script setup lang="ts">
import BaseButton from "../../components/ui/BaseButton.vue";
import ConfirmDialog from "../../components/ui/ConfirmDialog.vue";
import { formatDateTime } from "../../core/format";
import { OUTCOME_TEXT } from "./types";
import { useRestorePoint } from "./useRestorePoint";

defineProps<{
  /** Pırıl'ın oluşturduğu son noktanın zamanı (geçmişten). */
  lastCreatedMs: number | null;
}>();

const emit = defineEmits<{ created: [] }>();

const { confirming, creating, outcome, error, request, confirm, cancel } = useRestorePoint(() =>
  emit("created"),
);
</script>

<template>
  <section class="card" aria-labelledby="restore-title">
    <div class="card__text">
      <h2 id="restore-title" class="card__title">Geri yükleme noktası</h2>
      <p class="card__lead">
        Windows'un ayarlarının ve programlarının bir anlık görüntüsü. Bir şeyler ters giderse
        bilgisayarı bu ana döndürebilirsin.
      </p>
      <p class="card__meta num">
        {{
          lastCreatedMs !== null
            ? `Pırıl'ın oluşturduğu son nokta: ${formatDateTime(lastCreatedMs)}`
            : "Pırıl henüz nokta oluşturmadı."
        }}
      </p>
    </div>
    <BaseButton :disabled="creating" @click="request">
      {{ creating ? "Oluşturuluyor…" : "Nokta oluştur" }}
    </BaseButton>
  </section>

  <p
    v-if="outcome"
    class="notice"
    :class="`notice--${OUTCOME_TEXT[outcome].tone}`"
    role="status"
  >
    {{ OUTCOME_TEXT[outcome].message }}
  </p>
  <p v-if="error" class="notice notice--error" role="alert">{{ error }}</p>

  <ConfirmDialog
    :open="confirming"
    :busy="creating"
    title="Geri yükleme noktası oluşturulsun mu?"
    :confirm-label="creating ? 'Oluşturuluyor…' : 'Oluştur'"
    @confirm="confirm"
    @cancel="cancel"
  >
    <p>
      Bu iş yönetici izni ister. Windows birazdan “Bu uygulamanın değişiklik yapmasına izin
      veriyor musunuz?” diye soracak. Pırıl'ın kendisi yönetici olmadan çalışmaya devam eder.
    </p>
    <ul class="facts">
      <li>Oluşturmak bir dakika kadar sürebilir.</li>
      <li>Windows 24 saatte en fazla bir nokta oluşturur.</li>
      <li>Nokta kişisel ve geçici dosyaları geri getirmez; ayarlar ve programlar içindir.</li>
    </ul>
  </ConfirmDialog>
</template>

<style scoped>
.card {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--space-4);
  padding: var(--space-4) var(--space-5);
  border: 1px solid var(--color-line);
  border-radius: var(--radius-lg);
  background: var(--color-surface);
}

.card__title {
  font-size: var(--text-md);
}

.card__lead {
  max-width: 36rem;
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}

.card__meta {
  margin-top: var(--space-1);
  color: var(--color-text-subtle);
  font-size: var(--text-xs);
}

.notice {
  padding: var(--space-3) var(--space-4);
  border-radius: var(--radius);
}

.notice--success {
  background: var(--color-success-soft);
  color: var(--color-success);
}

.notice--info {
  background: var(--color-surface-sunken);
  color: var(--color-text);
}

.notice--error {
  background: var(--color-danger-soft);
  color: var(--color-danger);
}

.facts {
  display: flex;
  flex-direction: column;
  gap: var(--space-1);
  margin: 0;
  padding-left: var(--space-5);
  font-size: var(--text-sm);
}
</style>
