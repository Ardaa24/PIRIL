use std::sync::Arc;

use tauri::State;

use super::model::{ChangePlan, StartupItem};
use super::service;
use crate::error::{AppResult, run_blocking};
use crate::journal::ChangeJournal;

/// Tüm başlangıç öğelerini listeler.
#[tauri::command]
pub async fn list_startup_items() -> AppResult<Vec<StartupItem>> {
    run_blocking(|| Ok(service::list_items())).await
}

/// Kuru çalıştırma: Değişiklik yapılırsa ne yazılacağını döndürür, hiçbir şeyi değiştirmez.
#[tauri::command]
pub async fn preview_startup_change(id: String, enable: bool) -> AppResult<ChangePlan> {
    run_blocking(move || service::plan_change(&id, enable)).await
}

/// Onaylanan değişikliği uygular ve değişiklik kaydına yazar.
#[tauri::command]
pub async fn apply_startup_change(
    journal: State<'_, Arc<ChangeJournal>>,
    id: String,
    enable: bool,
) -> AppResult<StartupItem> {
    let journal = Arc::clone(&journal);
    run_blocking(move || service::apply_change(&id, enable, &journal)).await
}
