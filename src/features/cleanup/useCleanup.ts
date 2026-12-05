import { computed, onMounted, ref, shallowRef } from "vue";
import { toErrorMessage } from "../../core/errors";
import { runCleanup, scanCleanup } from "./api";
import type { CleanupCategory, CleanupOutcome, CleanupTarget } from "./types";

/**
 * Temizlik ekranının durumu ve güvenli akışı:
 * 1. scan          -> kuru çalıştırma, hiçbir şey silinmez
 * 2. requestClean  -> onay penceresi açılır
 * 3. confirmClean  -> seçilenler silinir (Rust önce kayda yazar), ardından yeniden taranır
 */
export function useCleanup() {
  const categories = shallowRef<CleanupCategory[]>([]);
  const scanning = ref(true);
  const error = ref<string | null>(null);

  const selected = ref<CleanupTarget[]>([]);
  const confirming = ref(false);
  const cleaning = ref(false);
  const lastOutcome = shallowRef<CleanupOutcome | null>(null);

  const selectedCategories = computed(() =>
    categories.value.filter((category) => selected.value.includes(category.target)),
  );
  const selectedBytes = computed(() =>
    selectedCategories.value.reduce((sum, category) => sum + category.totalBytes, 0),
  );
  const selectedFiles = computed(() =>
    selectedCategories.value.reduce((sum, category) => sum + category.fileCount, 0),
  );

  function isCleanable(category: CleanupCategory): boolean {
    return !category.requiresAdmin && category.fileCount > 0;
  }

  async function scan(): Promise<void> {
    scanning.value = true;
    try {
      categories.value = await scanCleanup();
      // Varsayılan seçim: içinde silinecek bir şey olan, kilitli olmayan her kategori.
      selected.value = categories.value.filter(isCleanable).map((category) => category.target);
      error.value = null;
    } catch (cause) {
      error.value = toErrorMessage(cause, "Geçici dosyalar taranamadı.");
    } finally {
      scanning.value = false;
    }
  }

  function toggle(target: CleanupTarget): void {
    selected.value = selected.value.includes(target)
      ? selected.value.filter((item) => item !== target)
      : [...selected.value, target];
  }

  function requestClean(): void {
    if (selectedFiles.value > 0) confirming.value = true;
  }

  async function confirmClean(): Promise<void> {
    cleaning.value = true;
    try {
      lastOutcome.value = await runCleanup(selected.value);
      error.value = null;
    } catch (cause) {
      error.value = toErrorMessage(cause, "Temizlik tamamlanamadı.");
    } finally {
      cleaning.value = false;
      confirming.value = false;
    }
    await scan();
  }

  function cancelClean(): void {
    confirming.value = false;
  }

  onMounted(scan);

  return {
    categories,
    scanning,
    error,
    selected,
    selectedCategories,
    selectedBytes,
    selectedFiles,
    confirming,
    cleaning,
    lastOutcome,
    isCleanable,
    scan,
    toggle,
    requestClean,
    confirmClean,
    cancelClean,
  };
}
