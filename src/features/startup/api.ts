import { invoke } from "@tauri-apps/api/core";
import type { ChangePlan, StartupItem } from "./types";

export function fetchStartupItems(): Promise<StartupItem[]> {
  return invoke<StartupItem[]>("list_startup_items");
}

/** Kuru çalıştırma: hiçbir şeyi değiştirmez, ne yapılacağını döndürür. */
export function previewStartupChange(id: string, enable: boolean): Promise<ChangePlan> {
  return invoke<ChangePlan>("preview_startup_change", { id, enable });
}

export function applyStartupChange(id: string, enable: boolean): Promise<StartupItem> {
  return invoke<StartupItem>("apply_startup_change", { id, enable });
}
