//! Pırıl'ın kendisinin değiştirmediği ayarlar için Windows Ayarlar'ın ilgili sayfasını açar.

use serde::Deserialize;

use crate::error::{AppResult, run_blocking};
use crate::shell;

/// Açılabilen Windows Ayarlar sayfaları. Arayüz adres değil yalnızca bu adlardan birini
/// gönderir.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SettingsPage {
    InstalledApps,
    Taskbar,
    Power,
    Colors,
    GameMode,
    GameCapture,
}

impl SettingsPage {
    fn address(self) -> &'static str {
        match self {
            Self::InstalledApps => "ms-settings:appsfeatures",
            Self::Taskbar => "ms-settings:taskbar",
            Self::Power => "ms-settings:powersleep",
            Self::Colors => "ms-settings:personalization-colors",
            Self::GameMode => "ms-settings:gaming-gamemode",
            Self::GameCapture => "ms-settings:gaming-gamedvr",
        }
    }
}

/// Sayfayı açar; değişikliği kullanıcı orada kendisi yapar.
#[tauri::command]
pub async fn open_settings_page(page: SettingsPage) -> AppResult<()> {
    run_blocking(move || shell::open(page.address())).await
}
