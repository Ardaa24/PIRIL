import { computed, onMounted, ref, shallowRef } from "vue";
import { toErrorMessage } from "../../core/errors";
import { fetchHistory } from "./api";
import type { HistoryEntry } from "./types";

/** Değişiklik geçmişinin durumu. */
export function useHistory() {
  const entries = shallowRef<HistoryEntry[]>([]);
  const loading = ref(true);
  const error = ref<string | null>(null);

  /**
   * "Temizlik başladı" kayıtları gösterilmez: Her hedefin "bitti" kaydı aynı bilgiyi
   * sonucuyla birlikte taşır. Başlangıç kaydı yine de dosyada, denetim için durur.
   */
  const visible = computed(() => entries.value.filter((entry) => entry.kind !== "cleanupStarted"));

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

  onMounted(load);

  return { entries: visible, loading, error, reload: load };
}
