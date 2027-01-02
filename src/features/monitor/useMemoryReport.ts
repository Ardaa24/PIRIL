import { ref, shallowRef } from "vue";
import { toErrorMessage } from "../../core/errors";
import { usePolling } from "../../core/usePolling";
import { fetchMemoryReport } from "./api";
import type { MemoryReport } from "./types";

/** Sistem özetinden seyrek: Tüm işlemleri okumak daha pahalıdır, bellek de yavaş değişir. */
const REFRESH_INTERVAL_MS = 10_000;

/** Bellek listesini yalnızca ekrandayken ve pencere görünürken yeniler (bkz. usePolling). */
export function useMemoryReport() {
  const report = shallowRef<MemoryReport | null>(null);
  const error = ref<string | null>(null);

  async function load(): Promise<void> {
    try {
      report.value = await fetchMemoryReport();
      error.value = null;
    } catch (cause) {
      error.value = toErrorMessage(cause, "Bellek kullanımı okunamadı.");
    }
  }

  usePolling(load, REFRESH_INTERVAL_MS);

  return { report, error, reload: load };
}
