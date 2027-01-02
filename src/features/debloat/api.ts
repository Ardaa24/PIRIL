import { invoke } from "@tauri-apps/api/core";
import type {
  DebloatGroup,
  DebloatPlan,
  DebloatReport,
  DebloatResult,
  OneDriveStatus,
  OnlineOnlyCount,
  SettingsPage,
} from "./types";

/** Bir grubun bu bilgisayardaki durumu. Sadece okur; yönetici izni gerekmez. */
export function fetchDebloatItems(group: DebloatGroup): Promise<DebloatReport> {
  return invoke<DebloatReport>("list_debloat_items", { group });
}

/** Kuru çalıştırma: hiçbir şeyi değiştirmez, onaylanırsa neyin değişeceğini döndürür. */
export function previewDebloat(ids: string[]): Promise<DebloatPlan> {
  return invoke<DebloatPlan>("preview_debloat", { ids });
}

/** Öğeleri kapatır. Rust her birini önce değişiklik kaydına yazar. */
export function applyDebloat(ids: string[]): Promise<DebloatResult[]> {
  return invoke<DebloatResult[]>("apply_debloat", { ids });
}

export function fetchOneDriveStatus(): Promise<OneDriveStatus> {
  return invoke<OneDriveStatus>("onedrive_status");
}

/** Dosyaları açmadan sayar; büyük klasörlerde saniyeler sürer. */
export function countOnlineOnlyFiles(): Promise<OnlineOnlyCount> {
  return invoke<OnlineOnlyCount>("count_online_only_files");
}

/** Windows Ayarlar'ın ilgili sayfasını açar; Pırıl orada bir şey değiştirmez. */
export function openSettingsPage(page: SettingsPage): Promise<void> {
  return invoke<void>("open_settings_page", { page });
}
