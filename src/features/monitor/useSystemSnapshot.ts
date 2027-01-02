import { ref, shallowRef } from "vue";
import { usePolling } from "../../core/usePolling";
import { hideSplash } from "../../core/splash";
import { toErrorMessage } from "../../core/errors";
import { fetchSystemSnapshot } from "./api";
import type { SystemSnapshot } from "./types";

/** Yenileme aralığı: canlı hissettirecek kadar sık, CPU'yu yormayacak kadar seyrek. */
export const REFRESH_INTERVAL_MS = 2000;

/**
 * Sistem özetini periyodik olarak çeker. Sadece bileşen ekrandayken ve pencere
 * görünürken çalışır (bkz. usePolling).
 */
export function useSystemSnapshot() {
  // shallowRef: Her yenilemede tüm nesne değiştiği için derin reaktiflik gereksiz.
  const snapshot = shallowRef<SystemSnapshot | null>(null);
  const error = ref<string | null>(null);

  async function load(): Promise<void> {
    try {
      snapshot.value = await fetchSystemSnapshot();
      error.value = null;
    } catch (cause) {
      error.value = toErrorMessage(cause, "Sistem bilgisi alınamadı.");
    } finally {
      // İlk veri (ya da hata) geldiğinde uygulama gerçekten hazırdır.
      hideSplash();
    }
  }

  usePolling(load, REFRESH_INTERVAL_MS);

  return { snapshot, error, reload: load };
}
