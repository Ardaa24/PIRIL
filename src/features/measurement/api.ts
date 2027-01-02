import { invoke } from "@tauri-apps/api/core";
import type { MeasurementReport, Phase } from "./types";

/** Kayıtlı ölçümleri okur; yeni ölçüm almaz. */
export function getMeasurementReport(): Promise<MeasurementReport> {
  return invoke<MeasurementReport>("measurement_report");
}

/** Yaklaşık 30 saniye sürer. Sistemde hiçbir şeyi değiştirmez. */
export function takeMeasurement(phase: Phase): Promise<MeasurementReport> {
  return invoke<MeasurementReport>("take_measurement", { phase });
}
