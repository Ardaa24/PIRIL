import { computed, onMounted, reactive, ref, shallowRef } from "vue";
import { toErrorMessage } from "../../core/errors";
import { useRestorePointGuard } from "../restore-point/useRestorePointGuard";
import { applyDebloat, fetchDebloatItems, previewDebloat } from "./api";
import type { DebloatGroup, DebloatItem, DebloatPlan, DebloatResult } from "./types";

const GROUP_ORDER: readonly DebloatGroup[] = [
  "suggestions",
  "background",
  "tasks",
  "features",
];

export interface GroupState {
  group: DebloatGroup;
  /** `null`: henüz okunmadı. */
  items: DebloatItem[] | null;
  incomplete: boolean;
  loading: boolean;
  error: string | null;
}

/**
 * Yalınlaştırma ekranının durumu ve güvenli kapatma akışı:
 * 1. load           -> Windows özellikleri dışındakiler hemen okunur. Windows özelliklerini okumak
 *                      saniyeler sürdüğü için yalnızca kullanıcı isteyince okunur.
 * 2. requestChange  -> kuru çalıştırma, plan onay penceresinde
 * 3. confirmChange  -> (istenirse) önce geri yükleme noktası, sonra kapatma
 * 4. cancelChange   -> hiçbir şey değişmez
 *
 * Hiçbir öğe kendiliğinden seçili gelmez; neyin gereksiz olduğuna kullanıcı karar verir.
 */
export function useDebloat() {
  const groups = reactive<GroupState[]>(
    GROUP_ORDER.map((group) => ({
      group,
      items: null,
      incomplete: false,
      loading: false,
      error: null,
    })),
  );
  const selected = ref<string[]>([]);
  /** Kapatılmış ama yeniden başlatma bekleyenler; Windows bunları hâlâ açık gösterebilir. */
  const waitingRestart = ref<string[]>([]);
  const error = ref<string | null>(null);

  const plan = shallowRef<DebloatPlan | null>(null);
  const preparing = ref(false);
  const restorePoint = useRestorePointGuard("Hiçbir şey kapatılmadı.");
  const phase = ref<"idle" | "restorePoint" | "applying">("idle");
  const results = shallowRef<DebloatResult[] | null>(null);

  const busy = computed(() => phase.value !== "idle");
  const loading = computed(() => groups.some((state) => state.loading));

  function canTurnOff(item: DebloatItem): boolean {
    return item.state === "on" && !waitingRestart.value.includes(item.id);
  }

  async function loadGroup(group: DebloatGroup): Promise<void> {
    const state = groups.find((entry) => entry.group === group);
    if (!state || state.loading) return;
    state.loading = true;
    try {
      const report = await fetchDebloatItems(group);
      state.items = report.items;
      state.incomplete = report.incomplete;
      state.error = null;
      const fixed = report.items.filter((item) => !canTurnOff(item)).map((item) => item.id);
      selected.value = selected.value.filter((id) => !fixed.includes(id));
    } catch (cause) {
      state.error = toErrorMessage(cause, "Bu bölüm okunamadı.");
    } finally {
      state.loading = false;
    }
  }

  /** Daha önce gösterilen grupları yeniden okur. */
  async function reload(): Promise<void> {
    const shown = groups.filter((state) => state.group !== "features" || state.items !== null);
    await Promise.all(shown.map((state) => loadGroup(state.group)));
  }

  function toggle(item: DebloatItem): void {
    if (!canTurnOff(item)) return;
    selected.value = selected.value.includes(item.id)
      ? selected.value.filter((id) => id !== item.id)
      : [...selected.value, item.id];
  }

  async function requestChange(): Promise<void> {
    if (selected.value.length === 0) return;
    preparing.value = true;
    try {
      plan.value = await previewDebloat(selected.value);
      restorePoint.reset();
      error.value = null;
    } catch (cause) {
      error.value = toErrorMessage(cause, "Değişiklik hazırlanamadı.");
    } finally {
      preparing.value = false;
    }
  }

  async function confirmChange(): Promise<void> {
    const current = plan.value;
    if (!current) return;
    if (current.items.length === 0) {
      cancelChange();
      return;
    }

    phase.value = "restorePoint";
    if (!(await restorePoint.ensure())) {
      phase.value = "idle";
      return;
    }

    phase.value = "applying";
    let failure: string | null = null;
    try {
      const applied = await applyDebloat(current.items.map((item) => item.id));
      results.value = [...applied, ...current.rejected];
      waitingRestart.value = [
        ...waitingRestart.value,
        ...applied
          .filter((result) => result.outcome === "pendingRestart")
          .map((result) => result.id),
      ];
    } catch (cause) {
      failure = toErrorMessage(cause, "Seçilenler kapatılamadı.");
    } finally {
      phase.value = "idle";
      cancelChange();
    }
    await reload();
    // Liste başarıyla yenilense de değişikliğin hatası görünür kalsın.
    if (failure) error.value = failure;
  }

  function cancelChange(): void {
    plan.value = null;
    restorePoint.reset();
  }

  function dismissResults(): void {
    results.value = null;
  }

  onMounted(reload);

  return {
    groups,
    selected,
    waitingRestart,
    error,
    plan,
    preparing,
    withRestorePoint: restorePoint.wanted,
    restoreNotice: restorePoint.notice,
    phase,
    busy,
    loading,
    results,
    canTurnOff,
    loadGroup,
    reload,
    toggle,
    requestChange,
    confirmChange,
    cancelChange,
    dismissResults,
  };
}
