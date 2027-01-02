import { ref } from "vue";
import { toErrorMessage } from "../../core/errors";
import { createRestorePoint } from "./api";
import { OUTCOME_TEXT } from "./types";

/**
 * Sistem değiştiren bir işlemden önceki geri yükleme noktası adımı. Nokta istenip de
 * oluşmazsa (izin verilmedi, Sistem Koruması kapalı...) işlem yapılmaz; onay penceresi açık
 * kalır ve kullanıcı bilerek noktasız devam edebilir.
 *
 * `unchangedNote`: uyarının sonuna eklenen cümle, örn. "Servisler değiştirilmedi."
 */
export function useRestorePointGuard(unchangedNote: string) {
  const wanted = ref(true);
  const notice = ref<string | null>(null);

  /** `true`: işleme devam edilebilir. */
  async function ensure(): Promise<boolean> {
    notice.value = null;
    if (!wanted.value) return true;
    try {
      const outcome = await createRestorePoint();
      if (outcome === "created" || outcome === "skippedRecent" || outcome === "unverified") {
        return true;
      }
      notice.value = `${OUTCOME_TEXT[outcome].message} ${unchangedNote}`;
    } catch (cause) {
      notice.value = `${toErrorMessage(cause, "Geri yükleme noktası oluşturulamadı.")} ${unchangedNote}`;
    }
    wanted.value = false;
    return false;
  }

  function reset(): void {
    wanted.value = true;
    notice.value = null;
  }

  return { wanted, notice, ensure, reset };
}
