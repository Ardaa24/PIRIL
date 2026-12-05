import { computed, onMounted, ref, shallowRef } from "vue";
import { toErrorMessage } from "../../core/errors";
import { createRestorePoint } from "../restore-point/api";
import { OUTCOME_TEXT as RESTORE_OUTCOME_TEXT } from "../restore-point/types";
import { fetchApps, previewAppRemoval, removeApps } from "./api";
import type { AppGroup, AppPackage, RemovalPlan, RemovalResult } from "./types";

const GROUP_ORDER: readonly AppGroup[] = ["recommended", "other", "protected"];

/** Aramada büyük/küçük harf ve Türkçe karakter farkı gözetilmez ("ı" / "I" dahil). */
function normalize(text: string): string {
  return text.toLocaleLowerCase("tr-TR");
}

/**
 * Uygulamalar ekranının durumu ve güvenli kaldırma akışı:
 * 1. load           -> liste (sadece okur); önerilenler varsayılan seçili
 * 2. requestRemove  -> kuru çalıştırma, plan onay penceresinde
 * 3. confirmRemove  -> (istenirse) önce geri yükleme noktası, sonra kaldırma
 *                      (Rust her paketi önce kayda yazar); sonuç paket paket gösterilir
 * 4. cancelRemove   -> hiçbir şey değişmez
 */
export function useApps() {
  const apps = shallowRef<AppPackage[]>([]);
  const loading = ref(true);
  const error = ref<string | null>(null);
  const query = ref("");
  const selected = ref<string[]>([]);

  const plan = shallowRef<RemovalPlan | null>(null);
  const preparing = ref(false);
  const withRestorePoint = ref(true);
  const restoreNotice = ref<string | null>(null);
  const phase = ref<"idle" | "restorePoint" | "removing">("idle");
  const results = shallowRef<RemovalResult[] | null>(null);

  const busy = computed(() => phase.value !== "idle");

  const groups = computed(() => {
    const needle = normalize(query.value.trim());
    const matches = needle
      ? apps.value.filter((app) =>
          [app.displayName, app.publisher, app.name].some((text) =>
            normalize(text).includes(needle),
          ),
        )
      : apps.value;
    return GROUP_ORDER.map((group) => ({
      group,
      apps: matches.filter((app) => app.group === group),
    })).filter((entry) => entry.apps.length > 0);
  });

  const selectedApps = computed(() =>
    apps.value.filter((app) => selected.value.includes(app.familyName)),
  );
  const selectedBytes = computed(() =>
    selectedApps.value.reduce((sum, app) => sum + (app.sizeBytes ?? 0), 0),
  );

  function isRemovable(app: AppPackage): boolean {
    return app.protectedReason === null;
  }

  async function load(): Promise<void> {
    loading.value = true;
    try {
      apps.value = await fetchApps();
      // Varsayılan seçim: önerilen listedekiler.
      selected.value = apps.value
        .filter((app) => app.group === "recommended")
        .map((app) => app.familyName);
      error.value = null;
    } catch (cause) {
      error.value = toErrorMessage(cause, "Uygulamalar okunamadı.");
    } finally {
      loading.value = false;
    }
  }

  function toggle(app: AppPackage): void {
    if (!isRemovable(app)) return;
    selected.value = selected.value.includes(app.familyName)
      ? selected.value.filter((name) => name !== app.familyName)
      : [...selected.value, app.familyName];
  }

  async function requestRemove(): Promise<void> {
    if (selected.value.length === 0) return;
    preparing.value = true;
    try {
      plan.value = await previewAppRemoval(selected.value);
      restoreNotice.value = null;
      error.value = null;
    } catch (cause) {
      error.value = toErrorMessage(cause, "Kaldırma hazırlanamadı.");
    } finally {
      preparing.value = false;
    }
  }

  /**
   * Geri yükleme noktası istenip de oluşmazsa (izin verilmedi, Sistem Koruması kapalı...)
   * kaldırma yapılmaz; pencere açık kalır ve kullanıcı bilerek noktasız devam edebilir.
   */
  async function ensureRestorePoint(): Promise<boolean> {
    if (!withRestorePoint.value) return true;
    phase.value = "restorePoint";
    try {
      const outcome = await createRestorePoint();
      if (outcome === "created" || outcome === "skippedRecent" || outcome === "unverified") {
        return true;
      }
      restoreNotice.value = `${RESTORE_OUTCOME_TEXT[outcome].message} Uygulamalar kaldırılmadı.`;
    } catch (cause) {
      restoreNotice.value = `${toErrorMessage(cause, "Geri yükleme noktası oluşturulamadı.")} Uygulamalar kaldırılmadı.`;
    }
    withRestorePoint.value = false;
    phase.value = "idle";
    return false;
  }

  async function confirmRemove(): Promise<void> {
    const current = plan.value;
    if (!current || current.items.length === 0) return;

    restoreNotice.value = null;
    if (!(await ensureRestorePoint())) return;

    phase.value = "removing";
    try {
      const removed = await removeApps(current.items.map((item) => item.familyName));
      results.value = [...current.rejected, ...removed.filter((r) => !isRejected(current, r))];
      error.value = null;
    } catch (cause) {
      error.value = toErrorMessage(cause, "Uygulamalar kaldırılamadı.");
    } finally {
      phase.value = "idle";
      plan.value = null;
      withRestorePoint.value = true;
    }
    await load();
  }

  function cancelRemove(): void {
    plan.value = null;
    restoreNotice.value = null;
    withRestorePoint.value = true;
  }

  function dismissResults(): void {
    results.value = null;
  }

  onMounted(load);

  return {
    apps,
    groups,
    loading,
    error,
    query,
    selected,
    selectedApps,
    selectedBytes,
    plan,
    preparing,
    withRestorePoint,
    restoreNotice,
    phase,
    busy,
    results,
    isRemovable,
    reload: load,
    toggle,
    requestRemove,
    confirmRemove,
    cancelRemove,
    dismissResults,
  };
}

/** Kuru çalıştırmada zaten reddedilenler sonuç listesinde iki kez görünmesin. */
function isRejected(plan: RemovalPlan, result: RemovalResult): boolean {
  return plan.rejected.some((rejected) => rejected.familyName === result.familyName);
}
