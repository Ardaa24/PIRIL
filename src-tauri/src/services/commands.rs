use super::model::ServiceInfo;
use super::service;
use crate::error::{AppResult, run_blocking};

/// Bu bilgisayardaki Win32 servislerini listeler. Hiçbir şeyi değiştirmez; yönetici izni
/// gerekmez.
#[tauri::command]
pub async fn list_services() -> AppResult<Vec<ServiceInfo>> {
    run_blocking(service::list_services).await
}
