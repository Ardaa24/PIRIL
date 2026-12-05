use super::model::AppPackage;
use super::service;
use crate::error::{AppResult, run_blocking};

/// Bu kullanıcıya kurulu hazır uygulamaları listeler. Hiçbir şeyi değiştirmez.
#[tauri::command]
pub async fn list_apps() -> AppResult<Vec<AppPackage>> {
    run_blocking(service::list_apps).await
}
