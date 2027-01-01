use std::sync::Arc;
use std::time::Duration;

use tauri::State;

use super::model::{ServiceChange, ServiceChangePlan, ServiceChangeResult, ServiceInfo};
use super::{change, service};
use crate::elevation::run_elevated;
use crate::error::{AppResult, run_blocking};
use crate::journal::ChangeJournal;

/// Başlangıç türü değiştirmek hızlıdır; süre UAC onayından sonra başlar.
const ELEVATED_TIMEOUT: Duration = Duration::from_secs(2 * 60);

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
    run_blocking(move || {
        change::execute(
            &service::list_services()?,
            &changes,
            &journal,
            |task| run_elevated(task, ELEVATED_TIMEOUT),
            service::list_services,
        )
    })
    .await
}
