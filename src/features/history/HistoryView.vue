<script setup lang="ts">
import { computed } from "vue";
import BaseButton from "../../components/ui/BaseButton.vue";
import ConfirmDialog from "../../components/ui/ConfirmDialog.vue";
import { GROUP_LOCATION_LABEL } from "../debloat/types";
import { SETTING_TEXT, valueText } from "../performance/types";
import RestorePointCard from "../restore-point/RestorePointCard.vue";
import { START_TYPE_TEXT } from "../services/types";
import HistoryRow from "./components/HistoryRow.vue";
import { useHistory } from "./useHistory";

const {
  entries,
  lastRestorePointMs,
  loading,
  error,
  pendingPlan,
  undoing,
  reload,
  requestUndo,
  confirmUndo,
  cancelUndo,
} = useHistory();

const dialogTitle = computed(() => {
  const plan = pendingPlan.value;
  if (!plan) return "";
  if (plan.kind === "startup") return `“${plan.itemName}” değişikliği geri alınsın mı?`;
  if (plan.kind === "service") return `“${plan.displayName}” servisi geri alınsın mı?`;
  if (plan.kind === "debloat") return `“${plan.name}” yeniden açılsın mı?`;
  if (plan.kind === "performance") return `${SETTING_TEXT[plan.setting]} geri alınsın mı?`;
  return plan.filesPresent
    ? `“${plan.displayName}” geri getirilsin mi?`
    : `“${plan.displayName}” geri getirilemiyor`;
});

/** Dosyalar yoksa tek seçenek Store sayfasını açmaktır (Store'da olmasa bile denenebilir). */
const confirmLabel = computed(() =>
  pendingPlan.value?.kind === "appRestore" && !pendingPlan.value.filesPresent
    ? "Store'da aç"
    : "Geri al",
);
</script>

<template>
  <div class="history">
    <header class="history__header">
      <div>
        <h1 class="history__title">Geçmiş</h1>
        <p class="history__lead">
          Pırıl'ın bu bilgisayarda yaptığı her değişiklik. Kayıt sadece burada tutulur, hiçbir
          yere gönderilmez.
        </p>
      </div>
      <BaseButton variant="ghost" :disabled="loading" @click="reload">Yenile</BaseButton>
    </header>

    <RestorePointCard :last-created-ms="lastRestorePointMs" @created="reload" />

    <p v-if="error" class="notice" role="alert">{{ error }}</p>

    <ul v-if="entries.length" class="panel">
      <HistoryRow v-for="entry in entries" :key="entry.id" :entry="entry">
        <template v-if="entry.undoable" #action>
          <BaseButton variant="ghost" :disabled="undoing" @click="requestUndo(entry)">
            Geri al
          </BaseButton>
        </template>
      </HistoryRow>
    </ul>
    <p v-else-if="!loading && !error" class="history__empty">
      Henüz bir değişiklik yok. Pırıl bir şeyi değiştirdiğinde burada görünecek.
    </p>

    <ConfirmDialog
      :open="pendingPlan !== null"
      :busy="undoing"
      :title="dialogTitle"
      :confirm-label="confirmLabel"
      @confirm="confirmUndo"
      @cancel="cancelUndo"
    >
      <template v-if="pendingPlan?.kind === 'appRestore'">
        <template v-if="pendingPlan.filesPresent">
          <p>
            Uygulama, bilgisayarda duran dosyalarından bu kullanıcı için yeniden kaydedilecek.
            İnternete çıkılmaz.
          </p>
          <dl class="plan">
            <dt>Uygulama</dt>
            <dd>{{ pendingPlan.displayName }}</dd>
            <dt>Yayıncı</dt>
            <dd>{{ pendingPlan.publisher || "Bilinmiyor" }}</dd>
            <dt>Sürüm</dt>
            <dd>{{ pendingPlan.version }}</dd>
          </dl>
          <p class="plan__note">Geri alma da Pırıl'ın değişiklik kaydına yazılır.</p>
        </template>
        <template v-else>
          <p>
            Bu uygulamanın dosyaları artık bilgisayarda yok, bu yüzden Pırıl onu internete
            çıkmadan geri getiremez.
          </p>
          <p v-if="pendingPlan.fromStore">
            İstersen Microsoft Store'daki sayfasını açabilirsin; kurulumu oradan sen yaparsın.
          </p>
          <p v-else>
            Bu uygulama Microsoft Store'dan gelmemiş; Store'da bulunmayabilir. Bilgisayarın
            üreticisinin sitesine bakman gerekebilir.
          </p>
        </template>
      </template>

      <template v-else-if="pendingPlan?.kind === 'service'">
        <p>
          Servisin başlangıç türü, Pırıl'ın değiştirmesinden önceki hâline dönecek. Windows yönetici
          izni isteyecek; servis şimdi başlatılmaz ya da durdurulmaz.
        </p>
        <dl class="plan">
          <dt>Servis</dt>
          <dd>{{ pendingPlan.name }}</dd>
          <dt>Şu an</dt>
          <dd>{{ START_TYPE_TEXT[pendingPlan.current] }}</dd>
          <dt>Geri alınınca</dt>
          <dd>{{ START_TYPE_TEXT[pendingPlan.restore] }}</dd>
        </dl>
        <p class="plan__note">
          Yeniden başlatınca etkili olur. Geri alma da Pırıl'ın değişiklik kaydına yazılır.
        </p>
      </template>

      <template v-else-if="pendingPlan?.kind === 'debloat'">
        <p v-if="pendingPlan.group === 'suggestions'">
          Bu ayar, Pırıl'ın değiştirmesinden önceki hâline dönecek. Yönetici izni gerekmez.
        </p>
        <p v-else-if="pendingPlan.group === 'background'">
          Karar yeniden Edge'in kendi ayarına bırakılacak. Windows yönetici izni isteyecek.
        </p>
        <p v-else-if="pendingPlan.group === 'features'">
          Bu özellik yeniden açılacak. Windows yönetici izni isteyecek; işlem birkaç dakika
          sürebilir ve tamamlanması için yeniden başlatma gerekebilir.
        </p>
        <p v-else>Bu görev yeniden açılacak. Windows yönetici izni isteyecek.</p>
        <p v-if="pendingPlan.reversibility === 'dataLost'">
          Özellik geri gelir, ama kapatılırken silinen veriler geri gelmez.
        </p>
        <dl class="plan">
          <dt>{{ GROUP_LOCATION_LABEL[pendingPlan.group] }}</dt>
          <dd>{{ pendingPlan.location }}</dd>
          <template v-for="value in pendingPlan.values" :key="value.name">
            <dt>Değer</dt>
            <dd>
              {{ value.name }}: {{ value.before ?? "(yok)" }} →
              {{ value.after ?? "(değer silinecek)" }}
            </dd>
          </template>
        </dl>
        <p class="plan__note">Geri alma da Pırıl'ın değişiklik kaydına yazılır.</p>
      </template>

      <template v-else-if="pendingPlan?.kind === 'performance'">
        <p>
          Bu ayar, Pırıl'ın değiştirmesinden önceki hâline dönecek. Yönetici izni gerekmez.
        </p>
        <dl class="plan">
          <dt>Şu an</dt>
          <dd>{{ valueText(pendingPlan.current) }}</dd>
          <dt>Geri alınınca</dt>
          <dd>{{ valueText(pendingPlan.restore) }}</dd>
        </dl>
        <p class="plan__note">Geri alma da Pırıl'ın değişiklik kaydına yazılır.</p>
      </template>

      <template v-else-if="pendingPlan?.kind === 'startup'">
        <p>
          {{
            pendingPlan.enabledAfter
              ? "Bu uygulama Windows açılışında yeniden otomatik başlayacak."
              : "Bu uygulama Windows açılışında artık otomatik başlamayacak."
          }}
        </p>

        <dl class="plan">
          <dt>Kayıt defteri</dt>
          <dd>{{ pendingPlan.registryPath }}</dd>
          <dt>Değer</dt>
          <dd>{{ pendingPlan.valueName }}</dd>
          <dt>Şu an</dt>
          <dd>{{ pendingPlan.currentValueHex ?? "(yok)" }}</dd>
          <dt>Yazılacak</dt>
          <dd>{{ pendingPlan.restoreValueHex ?? "(değer silinecek, açık kabul edilir)" }}</dd>
        </dl>

        <p class="plan__note">Geri alma da Pırıl'ın değişiklik kaydına yazılır.</p>
      </template>
    </ConfirmDialog>
  </div>
</template>

<style scoped>
.history {
  display: flex;
  flex-direction: column;
  gap: var(--space-4);
  max-width: 60rem;
}

.history__header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: var(--space-4);
}

.history__title {
  font-size: var(--text-xl);
}

.history__lead {
  max-width: 40rem;
  margin-top: var(--space-2);
  color: var(--color-text-muted);
}

.history__empty {
  color: var(--color-text-muted);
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

.plan {
  display: grid;
  grid-template-columns: auto 1fr;
  gap: var(--space-1) var(--space-3);
  margin: 0;
  padding: var(--space-3);
  border-radius: var(--radius);
  background: var(--color-surface-sunken);
  font-size: var(--text-sm);
}

.plan dt {
  color: var(--color-text-muted);
}

.plan dd {
  margin: 0;
  color: var(--color-text);
  font-family: var(--font-mono);
  font-size: var(--text-xs);
  overflow-wrap: anywhere;
}

.plan__note {
  font-size: var(--text-sm);
}
</style>
