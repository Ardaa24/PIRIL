import { computed, onMounted, ref, shallowRef } from "vue";
import { toErrorMessage } from "../../core/errors";
import { matchesSearch } from "../../core/search";
import { createRestorePoint } from "../restore-point/api";
import { OUTCOME_TEXT as RESTORE_OUTCOME_TEXT } from "../restore-point/types";
import { applyServiceChanges, fetchServices, previewServiceChanges } from "./api";
import type {
  ServiceChangePlan,
  ServiceChangeResult,
  ServiceGroup,
  ServiceInfo,
} from "./types";

const GROUP_ORDER: readonly ServiceGroup[] = ["recommended", "other", "protected"];

/**
 * Servisler ekranının durumu ve güvenli değiştirme akışı:
 * 1. load           -> liste (sadece okur); önerilenler varsayılan seçili
 * 2. requestChange  -> kuru çalıştırma, plan (eski → yeni) onay penceresinde
 * 3. confirmChange  -> (istenirse) önce geri yükleme noktası, sonra değişiklik
 *                      (Rust önce kayda yazar, sonra UAC ister); sonuç servis servis
 * 4. cancelChange   -> hiçbir şey değişmez
 */
export function useServices() {
  const services = shallowRef<ServiceInfo[]>([]);
  const loading = ref(true);
  const error = ref<string | null>(null);
  const query = ref("");
  const selected = ref<string[]>([]);

  const plan = shallowRef<ServiceChangePlan | null>(null);
  const preparing = ref(false);
  const withRestorePoint = ref(true);
  const restoreNotice = ref<string | null>(null);
  const phase = ref<"idle" | "restorePoint" | "applying">("idle");
  const results = shallowRef<ServiceChangeResult[] | null>(null);

  const busy = computed(() => phase.value !== "idle");
  const searching = computed(() => query.value.trim() !== "");

  const groups = computed(() => {
    const matches = services.value.filter((service) =>
      matchesSearch(query.value, [service.displayName, service.name, service.description]),
    );
    return GROUP_ORDER.map((group) => {
      const inGroup = matches.filter((service) => service.group === group);
      // Seçilebilenler üstte; Rust'tan gelen ada göre sıra kendi içlerinde korunur.
      const changeable = inGroup.filter((service) => service.changeTo !== null);
      const fixed = inGroup.filter((service) => service.changeTo === null);
      return { group, services: [...changeable, ...fixed], changeable: changeable.length };
    }).filter((entry) => entry.services.length > 0);
  });

  /** İlk açılışta önerilenler seçili gelir; yenilemede kullanıcının seçimi korunur. */
  let firstLoad = true;

  async function load(): Promise<void> {
    loading.value = true;
    try {
      services.value = await fetchServices();
      const changeable = services.value.filter((service) => service.changeTo !== null);
      selected.value = (
        firstLoad
          ? changeable.filter((service) => service.group === "recommended")
          : changeable.filter((service) => selected.value.includes(service.name))
      ).map((service) => service.name);
      firstLoad = false;
      error.value = null;
    } catch (cause) {
      error.value = toErrorMessage(cause, "Servisler okunamadı.");
    } finally {
      loading.value = false;
    }
  }

  function toggle(service: ServiceInfo): void {
    if (service.changeTo === null) return;
    selected.value = selected.value.includes(service.name)
      ? selected.value.filter((name) => name !== service.name)
      : [...selected.value, service.name];
  }

  async function requestChange(): Promise<void> {
    if (selected.value.length === 0) return;
    preparing.value = true;
    try {
      plan.value = await previewServiceChanges(selected.value);
      restoreNotice.value = null;
      error.value = null;
    } catch (cause) {
      error.value = toErrorMessage(cause, "Değişiklik hazırlanamadı.");
    } finally {
      preparing.value = false;
    }
  }

  /**
   * Geri yükleme noktası istenip de oluşmazsa servisler değiştirilmez; pencere açık kalır
   * ve kullanıcı bilerek noktasız devam edebilir.
   */
  async function ensureRestorePoint(): Promise<boolean> {
    if (!withRestorePoint.value) return true;
    phase.value = "restorePoint";
    try {
      const outcome = await createRestorePoint();
      if (outcome === "created" || outcome === "skippedRecent" || outcome === "unverified") {
        return true;
      }
      restoreNotice.value = `${RESTORE_OUTCOME_TEXT[outcome].message} Servisler değiştirilmedi.`;
    } catch (cause) {
      restoreNotice.value = `${toErrorMessage(cause, "Geri yükleme noktası oluşturulamadı.")} Servisler değiştirilmedi.`;
    }
    withRestorePoint.value = false;
    phase.value = "idle";
    return false;
  }

  async function confirmChange(): Promise<void> {
    const current = plan.value;
    if (!current) return;
    if (current.items.length === 0) {
      cancelChange();
      return;
    }

    restoreNotice.value = null;
    if (!(await ensureRestorePoint())) return;

    phase.value = "applying";
    let failure: string | null = null;
    try {
      const applied = await applyServiceChanges(
        current.items.map(({ name, from, to }) => ({ name, from, to })),
      );
      results.value = [...applied, ...current.rejected];
    } catch (cause) {
      failure = toErrorMessage(cause, "Servisler değiştirilemedi.");
    } finally {
      phase.value = "idle";
      cancelChange();
    }
    await load();
    // Liste başarıyla yenilense de değişikliğin hatası görünür kalsın.
    if (failure) error.value = failure;
  }

  function cancelChange(): void {
    plan.value = null;
    restoreNotice.value = null;
    withRestorePoint.value = true;
  }

  function dismissResults(): void {
    results.value = null;
  }

  onMounted(load);

  return {
    services,
    groups,
    searching,
    loading,
    error,
    query,
    selected,
    plan,
    preparing,
    withRestorePoint,
    restoreNotice,
    phase,
    busy,
    results,
    reload: load,
    toggle,
    requestChange,
    confirmChange,
    cancelChange,
    dismissResults,
  };
}
