<script setup lang="ts">
import BaseButton from "../../components/ui/BaseButton.vue";
import HistoryRow from "./components/HistoryRow.vue";
import { useHistory } from "./useHistory";

const { entries, loading, error, reload } = useHistory();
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

    <p v-if="error" class="notice" role="alert">{{ error }}</p>

    <ul v-if="entries.length" class="panel">
      <HistoryRow v-for="entry in entries" :key="entry.id" :entry="entry" />
    </ul>
    <p v-else-if="!loading && !error" class="history__empty">
      Henüz bir değişiklik yok. Pırıl bir şeyi değiştirdiğinde burada görünecek.
    </p>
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
</style>
