<script setup lang="ts">
import BaseButton from "../../components/ui/BaseButton.vue";
import ConfirmDialog from "../../components/ui/ConfirmDialog.vue";
import RestorePointCard from "../restore-point/RestorePointCard.vue";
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
      :title="pendingPlan ? `“${pendingPlan.itemName}” değişikliği geri alınsın mı?` : ''"
      confirm-label="Geri al"
      @confirm="confirmUndo"
      @cancel="cancelUndo"
    >
      <template v-if="pendingPlan">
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
