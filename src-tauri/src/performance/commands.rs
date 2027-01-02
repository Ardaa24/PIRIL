use super::model::PerformanceReport;
use super::service;
use crate::error::{AppResult, run_blocking};

/// Performans ve oyun ayarlarının şu anki durumu. Hiçbir şeyi değiştirmez.
#[tauri::command]
pub async fn performance_report() -> AppResult<PerformanceReport> {
    run_blocking(|| Ok(service::report())).await
}
