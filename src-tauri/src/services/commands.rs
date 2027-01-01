use std::sync::Arc;

use tauri::State;

use super::model::{ServiceChange, ServiceChangePlan, ServiceChangeResult, ServiceInfo};
use super::{change, service};
use crate::error::{AppResult, run_blocking};
use crate::journal::ChangeJournal;

/// Bu bilgisayardaki Win32 servislerini listeler. Hiçbir şeyi değiştirmez; yönetici izni
/// gerekmez.
#[tauri::command]
pub async fn list_services() -> AppResult<Vec<ServiceInfo>> {
    run_blocking(service::list_services).await
}

/// Kuru çalıştırma: Seçilen servislerin hangi türden hangi türe geçeceğini döndürür,
/// hiçbir şeyi değiştirmez.
#[tauri::command]
pub async fn preview_service_changes(names: Vec<String>) -> AppResult<ServiceChangePlan> {
    run_blocking(move || Ok(change::plan(&service::list_services()?, &names))).await
}

/// Onaylanan değişiklikleri önce kayda yazar, sonra tek bir UAC onayıyla uygular.
#[tauri::command]
pub async fn apply_service_changes(
    journal: State<'_, Arc<ChangeJournal>>,
    changes: Vec<ServiceChange>,
) -> AppResult<Vec<ServiceChangeResult>> {
    let journal = Arc::clone(&journal);
    run_blocking(move || change::execute_now(&journal, &changes, None)).await
}
