import { computed, onMounted, ref, shallowRef } from "vue";
import { toErrorMessage } from "../../core/errors";
import { getMeasurementReport, takeMeasurement } from "./api";
import { TIMING_WARNING, type MeasurementReport, type Phase, type Stage } from "./types";

/*
 * Ölçüm 30 saniye sürer; kullanıcı bu sırada başka bölüme geçip dönebilir. Ekran yeniden
 * kurulduğunda süren ölçüm unutulmasın diye durum bileşenin dışında tutulur.
 */
const report = shallowRef<MeasurementReport | null>(null);
const measuring = ref<Phase | null>(null);
const error = ref<string | null>(null);

function stageOf({ before, after, afterBlock }: MeasurementReport): Stage {
  if (!before) return "empty";
  if (after) return "done";
  return afterBlock ? "waiting" : "ready";
}

async function load(): Promise<void> {
  if (measuring.value) return;
  try {
    report.value = await getMeasurementReport();
    error.value = null;
  } catch (cause) {
    error.value = toErrorMessage(cause, "Ölçümler okunamadı.");
  }
}

async function measure(phase: Phase): Promise<void> {
  if (measuring.value) return;
  measuring.value = phase;
  error.value = null;
  try {
    report.value = await takeMeasurement(phase);
  } catch (cause) {
    error.value = toErrorMessage(cause, "Ölçüm tamamlanamadı.");
  } finally {
    measuring.value = null;
  }
}

/** Ölçüm ekranının durumu: önce ölç -> değiştir, yeniden başlat -> sonra ölç -> karşılaştır. */
export function useMeasurement() {
  /** Yeni "önce" ölçümü eskisini sileceği için sorulur. */
  const confirmingReset = ref(false);

  const stage = computed(() => (report.value ? stageOf(report.value) : null));
  const timingWarning = computed(() =>
    report.value && stage.value !== "waiting" ? TIMING_WARNING[report.value.currentTiming] : null,
  );

  function requestBefore(): void {
    if (report.value?.before) confirmingReset.value = true;
    else void measure("before");
  }

  function confirmReset(): void {
    confirmingReset.value = false;
    void measure("before");
  }

  function cancelReset(): void {
    confirmingReset.value = false;
  }

  onMounted(load);

  return {
    report,
    measuring,
    error,
    stage,
    timingWarning,
    confirmingReset,
    requestBefore,
    measureAfter: () => measure("after"),
    confirmReset,
    cancelReset,
  };
}
