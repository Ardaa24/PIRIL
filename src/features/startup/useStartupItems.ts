import { computed, onMounted, ref, shallowRef } from "vue";
import { toErrorMessage } from "../../core/errors";
import { applyStartupChange, fetchStartupItems, previewStartupChange } from "./api";
import type { ChangePlan, StartupItem } from "./types";

/**
 * Başlangıç öğelerinin durumu ve güvenli değişiklik akışı:
 * 1. requestToggle -> kuru çalıştırma, plan onay penceresinde gösterilir
 * 2. confirmChange -> değişiklik uygulanır (Rust tarafı önce kayda yazar)
 * 3. cancelChange  -> hiçbir şey değişmez
 */
export function useStartupItems() {
  const items = shallowRef<StartupItem[]>([]);
  const loading = ref(true);
  const error = ref<string | null>(null);

  const pendingPlan = shallowRef<ChangePlan | null>(null);
  const applying = ref(false);
  const lastChangedId = ref<string | null>(null);

  const enabledCount = computed(() => items.value.filter((item) => item.enabled).length);

  async function load(): Promise<void> {
    loading.value = true;
    try {
      items.value = await fetchStartupItems();
      error.value = null;
    } catch (cause) {
      error.value = toErrorMessage(cause, "Başlangıç uygulamaları okunamadı.");
    } finally {
      loading.value = false;
    }
  }

  async function requestToggle(item: StartupItem): Promise<void> {
    try {
      pendingPlan.value = await previewStartupChange(item.id, !item.enabled);
      error.value = null;
    } catch (cause) {
      error.value = toErrorMessage(cause, "Değişiklik hazırlanamadı.");
    }
  }

  async function confirmChange(): Promise<void> {
    const plan = pendingPlan.value;
    if (!plan) return;

    applying.value = true;
    try {
      const updated = await applyStartupChange(plan.itemId, plan.enable);
      items.value = items.value.map((item) => (item.id === updated.id ? updated : item));
      // Aynı satır ikinci kez değişirse vurgu animasyonu yeniden başlasın diye bir kare boşluk.
      lastChangedId.value = null;
      requestAnimationFrame(() => (lastChangedId.value = updated.id));
      error.value = null;
    } catch (cause) {
      error.value = toErrorMessage(cause, "Değişiklik uygulanamadı.");
    } finally {
      applying.value = false;
      pendingPlan.value = null;
    }
  }

  function cancelChange(): void {
    pendingPlan.value = null;
  }

  onMounted(load);

  return {
    items,
    loading,
    error,
    enabledCount,
    pendingPlan,
    applying,
    lastChangedId,
    reload: load,
    requestToggle,
    confirmChange,
    cancelChange,
  };
}
