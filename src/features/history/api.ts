import { invoke } from "@tauri-apps/api/core";
import type { HistoryEntry } from "./types";

/** Değişiklik geçmişi, en yenisi üstte. Sadece okur. */
export function fetchHistory(): Promise<HistoryEntry[]> {
  return invoke<HistoryEntry[]>("list_changes");
}
