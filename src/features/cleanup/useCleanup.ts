import { computed, onMounted, ref, shallowRef } from "vue";
import { toErrorMessage } from "../../core/errors";
import { runCleanup, scanCleanup } from "./api";
import {
  CLEANUP_TARGETS,
  categoryState,
  type CleanupCategory,
  type CleanupOutcome,
  type CleanupTarget,
  type ScanStep,
} from "./types";

/**
 * Kullanıcının taramayı "görmesi" için her adım en az bu kadar ekranda kalır.
 * 4 hedef x 1250 ms: inceleme ekranı en az 5 saniye sürer. Sonuçlar gerçektir;
 * sadece gösterimleri bekletilir.
 */
const STEP_MIN_MS = 1250;
/** Son adımın onay işareti çizildikten sonra listeye geçmeden önceki kısa nefes. */
const FINISH_PAUSE_MS = 450;

const wait = (ms: number) => new Promise<void>((resolve) => window.setTimeout(resolve, ms));

/**
 * Temizlik ekranının durumu ve güvenli akışı:
 * 1. scan          -> kuru çalıştırma, hiçbir şey silinmez
 * 2. requestClean  -> onay penceresi açılır
 * 3. confirmClean  -> seçilenler silinir (Rust önce kayda yazar), ardından yeniden taranır
 */
export function useCleanup() {
  const categories = shallowRef<CleanupCategory[]>([]);
  const scanning = ref(true);
  /** Tam ekran inceleme sahnesi gösteriliyor mu (temizlik sonrası hızlı taramada gösterilmez). */
  const inspecting = ref(true);
  const steps = shallowRef<ScanStep[]>([]);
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
    return categoryState(category) === "found";
  }

  function setStep(index: number, change: Partial<ScanStep>): void {
    steps.value = steps.value.map((step, i) => (i === index ? { ...step, ...change } : step));
  }

  /**
   * Tüm hedefler arka planda aynı anda taranır; sonuçlar ekranda sırayla açılır.
   * `paced` ise her adım en az STEP_MIN_MS görünür (temizlik sonrası hızlı tarama için false).
   */
  async function collect(paced: boolean): Promise<CleanupCategory[]> {
    steps.value = CLEANUP_TARGETS.map((target) => ({ target, status: "pending", category: null }));
    const pending = CLEANUP_TARGETS.map((target) => scanCleanup(target));
    // Sırası gelmeden hata veren tarama "yakalanmamış hata" uyarısı üretmesin.
    pending.forEach((promise) => promise.catch(() => undefined));

    const results: CleanupCategory[] = [];
    for (const [index, promise] of pending.entries()) {
      setStep(index, { status: "active" });
      const [category] = await Promise.all([promise, paced ? wait(STEP_MIN_MS) : undefined]);
      setStep(index, { status: "done", category });
      results.push(category);
    }
    if (paced) await wait(FINISH_PAUSE_MS);
    return results;
  }

  async function scan(paced = true): Promise<void> {
    scanning.value = true;
    inspecting.value = paced;
    try {
      categories.value = await collect(paced);
      // Varsayılan seçim: içinde silinecek bir şey olan, kilitli olmayan her kategori.
      selected.value = categories.value.filter(isCleanable).map((category) => category.target);
      error.value = null;
    } catch (cause) {
      error.value = toErrorMessage(cause, "Geçici dosyalar taranamadı.");
    } finally {
      scanning.value = false;
      inspecting.value = false;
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
    await scan(false);
  }

  function cancelClean(): void {
    confirming.value = false;
  }

  onMounted(() => scan());

  return {
    categories,
    scanning,
    inspecting,
    steps,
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
