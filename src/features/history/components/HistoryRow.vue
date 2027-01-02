<script setup lang="ts">
import { computed } from "vue";
import { formatDateTime } from "../../../core/format";
import { describeEntry } from "../describe";
import type { HistoryEntry } from "../types";

const props = defineProps<{ entry: HistoryEntry }>();

const text = computed(() => describeEntry(props.entry));
const permanent = computed(() => props.entry.kind === "cleanupFinished");
/** Gerçekleşmemiş işlemler: geri alınacak bir şey yok. */
const failed = computed(
  () =>
    props.entry.kind === "appRemovalFailed" ||
    props.entry.kind === "appRestoreFailed" ||
    ((props.entry.kind === "serviceChangeFailed" ||
      props.entry.kind === "debloatChangeFailed" ||
      props.entry.kind === "performanceChangeFailed") &&
      props.entry.outcome !== "unverified"),
);
const undone = computed(() => props.entry.undoneBy !== null && !props.entry.notApplied);
</script>

<template>
  <li
    class="row"
    :class="{
      'row--undone': undone || entry.notApplied,
      'row--muted': entry.kind === 'unreadable',
    }"
  >
    <span class="row__marker" :class="`row__marker--${entry.kind}`" aria-hidden="true"></span>
    <div class="row__main">
      <p class="row__title">{{ text.title }}</p>
      <p class="row__detail num">{{ text.detail }}</p>
    </div>
    <div class="row__side">
      <time v-if="entry.timestampMs !== null" class="row__time num">
        {{ formatDateTime(entry.timestampMs) }}
      </time>
      <span v-if="entry.notApplied" class="chip chip--quiet">Uygulanmadı</span>
      <span v-else-if="undone" class="chip">Geri alındı</span>
      <span v-else-if="permanent" class="chip chip--quiet">Geri alınamaz</span>
      <span v-else-if="failed" class="chip chip--quiet">Değişiklik olmadı</span>
      <slot name="action" />
    </div>
  </li>
</template>

<style scoped>
.row {
  display: flex;
  align-items: flex-start;
  gap: var(--space-3);
  padding: var(--space-3) var(--space-4);
  border-bottom: 1px solid var(--color-line);
}

.row:last-child {
  border-bottom: none;
}

.row__marker {
  flex-shrink: 0;
  width: 0.5rem;
  height: 0.5rem;
  margin-top: 0.45rem;
  border-radius: 50%;
  background: var(--color-line-strong);
}

.row__marker--startupToggled {
  background: var(--color-accent);
}

.row__marker--cleanupFinished {
  background: var(--color-success);
}

.row__marker--restorePointCreated {
  background: var(--color-text);
}

.row__marker--appRemoved,
.row__marker--appRestored,
.row__marker--serviceStartTypeChanged,
.row__marker--debloatChanged,
.row__marker--performanceChanged {
  background: var(--color-accent);
}

.row__marker--appRemovalFailed,
.row__marker--appRestoreFailed,
.row__marker--serviceChangeFailed,
.row__marker--debloatChangeFailed,
.row__marker--performanceChangeFailed {
  background: var(--color-danger);
}

.row__main {
  flex: 1;
  min-width: 0;
}

.row__title {
  font-weight: var(--weight-medium);
}

.row--undone .row__title {
  color: var(--color-text-muted);
  text-decoration: line-through;
  text-decoration-color: var(--color-line-strong);
}

.row--muted .row__title {
  color: var(--color-text-muted);
}

.row__detail {
  color: var(--color-text-muted);
  font-size: var(--text-sm);
}

.row__side {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: var(--space-1);
  flex-shrink: 0;
}

.row__time {
  color: var(--color-text-subtle);
  font-size: var(--text-xs);
}

.chip {
  padding: 0.1rem var(--space-2);
  border-radius: var(--radius-full);
  background: var(--color-surface-sunken);
  color: var(--color-text-muted);
  font-size: var(--text-xs);
}

.chip--quiet {
  background: transparent;
  color: var(--color-text-subtle);
}
</style>
