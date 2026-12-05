import { ref } from "vue";
import { toErrorMessage } from "../../core/errors";
import { createRestorePoint } from "./api";
import type { RestorePointOutcome } from "./types";

/**
 * Geri yükleme noktası akışı: onay penceresi -> UAC -> sonuç.
 * Adım 8-9'daki riskli işlemler de aynı akışı kullanacak.
 */
export function useRestorePoint(onCreated?: () => void) {
  const confirming = ref(false);
  const creating = ref(false);
  const outcome = ref<RestorePointOutcome | null>(null);
  const error = ref<string | null>(null);

  function request(): void {
    outcome.value = null;
    error.value = null;
    confirming.value = true;
  }

  async function confirm(): Promise<void> {
    creating.value = true;
    try {
      outcome.value = await createRestorePoint();
      if (outcome.value === "created") onCreated?.();
    } catch (cause) {
      error.value = toErrorMessage(cause, "Geri yükleme noktası oluşturulamadı.");
    } finally {
      creating.value = false;
      confirming.value = false;
    }
  }

  function cancel(): void {
    confirming.value = false;
  }

  return { confirming, creating, outcome, error, request, confirm, cancel };
}
