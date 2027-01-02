import { invoke } from "@tauri-apps/api/core";
import type { AppPackage, RemovalPlan, RemovalResult } from "./types";

/** Bu kullanıcıya kurulu hazır uygulamalar. Sadece okur. */
export function fetchApps(): Promise<AppPackage[]> {
  return invoke<AppPackage[]>("list_apps");
}

/** Kuru çalıştırma: hiçbir şeyi değiştirmez, onaylanırsa neyin kaldırılacağını döndürür. */
export function previewAppRemoval(familyNames: string[]): Promise<RemovalPlan> {
  return invoke<RemovalPlan>("preview_app_removal", { familyNames });
}

/** Uygulamaları bu kullanıcı için kaldırır. Rust her birini önce değişiklik kaydına yazar. */
export function removeApps(familyNames: string[]): Promise<RemovalResult[]> {
  return invoke<RemovalResult[]>("remove_apps", { familyNames });
}

/** Uygulamanın Windows Ayarlar'daki sayfasını açar; Pırıl orada bir şey değiştirmez. */
export function openAppSettings(familyName: string): Promise<void> {
  return invoke<void>("open_app_settings", { familyName });
}
