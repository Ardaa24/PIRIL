import { invoke } from "@tauri-apps/api/core";
import type { PerformanceReport, Setting, SettingChange, SettingValue } from "./types";

/** Ayarların şu anki durumu. Sadece okur. */
export function fetchPerformanceReport(): Promise<PerformanceReport> {
  return invoke<PerformanceReport>("performance_report");
}

/** Kuru çalıştırma: hiçbir şeyi değiştirmez, onaylanırsa neyin değişeceğini döndürür. */
export function previewPerformanceChange(
  setting: Setting,
  value: SettingValue,
): Promise<SettingChange> {
  return invoke<SettingChange>("preview_performance_change", { setting, value });
}

/** Tek bir ayarı değiştirir. Rust önce değişiklik kaydına yazar. */
export function applyPerformanceChange(setting: Setting, value: SettingValue): Promise<void> {
  return invoke<void>("apply_performance_change", { setting, value });
}
