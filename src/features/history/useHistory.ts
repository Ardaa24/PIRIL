import { computed, onMounted, ref, shallowRef } from "vue";
import { toErrorMessage } from "../../core/errors";
import { applyUndo, fetchHistory, openStorePage, previewUndo } from "./api";
import type { HistoryEntry, UndoPlan } from "./types";

/**
 * Değişiklik geçmişinin durumu ve Geri Al akışı:
 * 1. requestUndo  -> kuru çalıştırma (çakışma burada yakalanır), plan onay penceresinde
 * 2. confirmUndo  -> geri alma uygulanır (Rust önce kayda yazar), liste yenilenir
 * 3. cancelUndo   -> hiçbir şey değişmez
 */
export function useHistory() {
  const entries = shallowRef<HistoryEntry[]>([]);
  const loading = ref(true);
  const error = ref<string | null>(null);

  const pendingPlan = shallowRef<UndoPlan | null>(null);
  const undoing = ref(false);

  /**
   * "Temizlik başladı" kayıtları gösterilmez: Her hedefin "bitti" kaydı aynı bilgiyi
   * sonucuyla birlikte taşır. Başlangıç kaydı yine de dosyada, denetim için durur.
   */
  const visible = computed(() =>
    entries.value.filter(
      (entry) =>
        entry.kind !== "cleanupStarted" &&
        // Başarısız bir geri getirme denemesi: hemen yanındaki "geri getirilemedi" kaydı
        // aynı şeyi nedeniyle söyler; ikisini birden göstermek kafa karıştırır.
        !(entry.kind === "appRestored" && entry.undoneBy !== null),
    ),
  );

  /** Liste en yeniden eskiye sıralı: ilk eşleşen en son noktadır. */
  const lastRestorePointMs = computed(
    () => entries.value.find((entry) => entry.kind === "restorePointCreated")?.timestampMs ?? null,
  );

  async function load(): Promise<void> {
    loading.value = true;
    try {
      entries.value = await fetchHistory();
      error.value = null;
    } catch (cause) {
      error.value = toErrorMessage(cause, "Değişiklik geçmişi okunamadı.");
    } finally {
      loading.value = false;
    }
  }

  async function requestUndo(entry: HistoryEntry): Promise<void> {
    try {
      pendingPlan.value = await previewUndo(entry.id);
      error.value = null;
    } catch (cause) {
      error.value = toErrorMessage(cause, "Geri alma hazırlanamadı.");
    }
  }

  async function confirmUndo(): Promise<void> {
    const plan = pendingPlan.value;
    if (!plan) return;

    // Dosyalar yoksa geri alma yapılamaz; onay, Store sayfasını açmak demektir.
    if (plan.kind === "appRestore" && !plan.filesPresent) {
      try {
        await openStorePage(plan.entryId);
        error.value = null;
      } catch (cause) {
        error.value = toErrorMessage(cause, "Microsoft Store açılamadı.");
      } finally {
        pendingPlan.value = null;
      }
      return;
    }

    undoing.value = true;
    try {
      await applyUndo(plan.entryId);
      error.value = null;
    } catch (cause) {
      error.value = toErrorMessage(cause, "Geri alma uygulanamadı.");
    } finally {
      undoing.value = false;
      pendingPlan.value = null;
    }
    await load();
  }

  function cancelUndo(): void {
    pendingPlan.value = null;
  }

  onMounted(load);

  return {
    entries: visible,
    lastRestorePointMs,
    loading,
    error,
    pendingPlan,
    undoing,
    reload: load,
    requestUndo,
    confirmUndo,
    cancelUndo,
  };
}
