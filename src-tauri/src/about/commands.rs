use serde::Deserialize;
use tauri::path::BaseDirectory;
use tauri::{AppHandle, Manager};

use crate::error::{AppError, AppResult, run_blocking};
use crate::shell;

/// Kurulumla birlikte gelen lisans dosyası (bkz. tauri.conf.json `resources`).
const NOTICES_FILE: &str = "THIRD-PARTY-NOTICES.txt";

/// Hakkında ekranından açılabilecek hedefler. Arayüz adres değil yalnızca bu adlardan
/// birini gönderir; böylece rastgele bir bağlantı ya da dosya açtırılamaz.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AboutTarget {
    SourceCode,
    ThirdPartyNotices,
}

/// Uygulamanın sürümü. `env!`, değeri derleme sırasında Cargo.toml'dan alır.
#[tauri::command]
pub fn app_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Kullanıcının seçtiği hedefi Windows'a açtırır. Pırıl internete istek göndermez;
/// kaynak kod sayfasını varsayılan tarayıcı açar.
#[tauri::command]
pub async fn open_about_target(app: AppHandle, target: AboutTarget) -> AppResult<()> {
    run_blocking(move || match target {
        AboutTarget::SourceCode => shell::open(env!("CARGO_PKG_REPOSITORY")),
        AboutTarget::ThirdPartyNotices => {
            let path = app
                .path()
                .resolve(NOTICES_FILE, BaseDirectory::Resource)
                .map_err(|_| AppError::OpenFailed)?;
            shell::open(&path.to_string_lossy())
        }
    })
    .await
}
