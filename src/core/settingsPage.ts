import { invoke } from "@tauri-apps/api/core";

/** Açılabilecek Windows Ayarlar sayfaları; adresleri Rust tarafı bilir. */
export type SettingsPage =
  | "installedApps"
  | "taskbar"
  | "power"
  | "colors"
  | "gameMode"
  | "gameCapture";

/** Windows Ayarlar'ın ilgili sayfasını açar; Pırıl orada bir şey değiştirmez. */
export function openSettingsPage(page: SettingsPage): Promise<void> {
  return invoke<void>("open_settings_page", { page });
}
