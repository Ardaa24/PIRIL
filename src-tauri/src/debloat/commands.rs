use std::sync::Arc;

use tauri::State;

use super::machine::ThisMachine;
use super::model::{DebloatGroup, DebloatPlan, DebloatReport, DebloatResult};
use super::onedrive::{self, OneDriveStatus, OnlineOnlyCount};
use super::{change, service};
use crate::error::{AppResult, run_blocking};
use crate::journal::ChangeJournal;

/// Kataloğun bir grubunu bu bilgisayardaki durumla listeler. Hiçbir şeyi değiştirmez.
#[tauri::command]
pub async fn list_debloat_items(group: DebloatGroup) -> AppResult<DebloatReport> {
    run_blocking(move || service::list_items(group)).await
}

/// Kuru çalıştırma: Seçilen öğeler kapatılırsa neyin değişeceğini döndürür.
#[tauri::command]
pub async fn preview_debloat(ids: Vec<String>) -> AppResult<DebloatPlan> {
    run_blocking(move || Ok(change::plan(&ThisMachine, &ids))).await
}

/// Onaylanan öğeleri önce kayda yazar, sonra kapatır. Yönetici isteyen öğe varsa tek
/// bir UAC onayı istenir.
#[tauri::command]
pub async fn apply_debloat(
    journal: State<'_, Arc<ChangeJournal>>,
    ids: Vec<String>,
) -> AppResult<Vec<DebloatResult>> {
    let journal = Arc::clone(&journal);
    run_blocking(move || change::turn_off(&ThisMachine, &ids, &journal)).await
}

/// Hangi kişisel klasörlerin OneDrive'ın içinde durduğu. Sadece okur.
#[tauri::command]
pub async fn onedrive_status() -> AppResult<OneDriveStatus> {
    run_blocking(|| Ok(onedrive::status())).await
}

/// OneDrive'da olup bu bilgisayarda olmayan dosyaların sayısı. Büyük klasörlerde saniyeler
/// sürer; bu yüzden yalnızca kullanıcı isteyince çağrılır.
#[tauri::command]
pub async fn count_online_only_files() -> AppResult<OnlineOnlyCount> {
    run_blocking(|| Ok(onedrive::count_online_only())).await
}
