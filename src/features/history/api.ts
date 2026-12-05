import { invoke } from "@tauri-apps/api/core";
import type { HistoryEntry, UndoPlan } from "./types";

/** Değişiklik geçmişi, en yenisi üstte. Sadece okur. */
export function fetchHistory(): Promise<HistoryEntry[]> {
  return invoke<HistoryEntry[]>("list_changes");
}

/** Kuru çalıştırma: hiçbir şeyi değiştirmez, geri alınırsa ne yazılacağını döndürür. */
export function previewUndo(entryId: number): Promise<UndoPlan> {
  return invoke<UndoPlan>("preview_undo", { entryId });
}

export function applyUndo(entryId: number): Promise<void> {
  return invoke<void>("apply_undo", { entryId });
}
