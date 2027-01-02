use std::sync::Arc;

use tauri::State;

use super::model::{PerformanceReport, Setting, SettingChange, SettingValue};
use super::{change, service};
use crate::error::{AppResult, run_blocking};
use crate::journal::ChangeJournal;

/// Performans ve oyun ayarlarının şu anki durumu. Hiçbir şeyi değiştirmez.
#[tauri::command]
pub async fn performance_report() -> AppResult<PerformanceReport> {
    run_blocking(|| Ok(service::report())).await
}

/// Kuru çalıştırma: Onaylanırsa ayarın hangi değerden hangisine geçeceğini döndürür.
#[tauri::command]
pub async fn preview_performance_change(
    setting: Setting,
    value: SettingValue,
) -> AppResult<SettingChange> {
    run_blocking(move || change::plan(setting, value)).await
}

/// Onaylanan tek bir ayarı önce kayda yazar, sonra değiştirir. Yönetici izni istemez.
#[tauri::command]
pub async fn apply_performance_change(
    journal: State<'_, Arc<ChangeJournal>>,
    setting: Setting,
    value: SettingValue,
) -> AppResult<()> {
    let journal = Arc::clone(&journal);
    run_blocking(move || change::apply(&journal, setting, value)).await
}
