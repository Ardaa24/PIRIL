<script setup lang="ts">
import BaseButton from "../../components/ui/BaseButton.vue";
import ConfirmDialog from "../../components/ui/ConfirmDialog.vue";
import StartupRow from "./components/StartupRow.vue";
import { useStartupItems } from "./useStartupItems";

const {
  items,
  loading,
  error,
  enabledCount,
  pendingPlan,
  applying,
  lastChangedId,
  reload,
  requestToggle,
  confirmChange,
  cancelChange,
} = useStartupItems();
</script>

<template>
  <div class="startup">
    <header class="startup__header">
      <div>
        <h1 class="startup__title">Başlangıç</h1>
        <p class="startup__lead">
          Windows açılırken kendiliğinden başlayan uygulamalar. Kapattığın uygulama silinmez,
          sadece açılışta başlamaz.
        </p>
      </div>
      <BaseButton variant="ghost" :disabled="loading" @click="reload">Yenile</BaseButton>
    </header>

    <p v-if="error" class="notice" role="alert">{{ error }}</p>

    <p v-if="!loading" class="startup__summary num">
      {{ items.length }} uygulama · {{ enabledCount }} tanesi açılışta başlıyor
    </p>

    <ul v-if="items.length" class="panel">
      <StartupRow
        v-for="item in items"
        :key="item.id"
        :item="item"
        :just-changed="item.id === lastChangedId"
        @toggle="requestToggle(item)"
      />
    </ul>
    <p v-else-if="!loading" class="startup__empty">Açılışta başlayan bir uygulama yok.</p>

    <ConfirmDialog
      :open="pendingPlan !== null"
      :busy="applying"
      :title="
        pendingPlan
          ? `“${pendingPlan.itemName}” ${pendingPlan.enable ? 'açılışta başlasın' : 'açılışta başlamasın'} mı?`
          : ''
      "
      :confirm-label="pendingPlan?.enable ? 'Aç' : 'Kapat'"
      @confirm="confirmChange"
      @cancel="cancelChange"
    >
      <template v-if="pendingPlan">
        <p>
          {{
            pendingPlan.enable
              ? "Bu uygulama Windows açılışında yeniden otomatik başlayacak."
              : "Bu uygulama Windows açılışında artık otomatik başlamayacak."
          }}
          Uygulamanın kendisi ve kaydı silinmez; istediğin zaman geri değiştirebilirsin.
        </p>

        <dl class="plan">
          <dt>Kayıt defteri</dt>
          <dd>{{ pendingPlan.registryPath }}</dd>
          <dt>Değer</dt>
          <dd>{{ pendingPlan.valueName }}</dd>
          <dt>Şu an</dt>
          <dd>{{ pendingPlan.currentValueHex ?? "(yok, açık kabul edilir)" }}</dd>
          <dt>Yazılacak</dt>
          <dd>{{ pendingPlan.newValueHex }}</dd>
        </dl>

        <p class="plan__note">Bu değişiklik, Pırıl'ın değişiklik kaydına yazılır.</p>
      </template>
    </ConfirmDialog>
  </div>
</template>

<style scoped>
.startup {
  display: flex;
  flex-direction: column;
  gap: var(--space-4);
  max-width: 60rem;
}

.startup__header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: var(--space-4);
}

.startup__title {
  font-size: var(--text-xl);
}

.startup__lead {
  max-width: 40rem;
  margin-top: var(--space-2);
  color: var(--color-text-muted);
}

.startup__summary,
.startup__empty {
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
