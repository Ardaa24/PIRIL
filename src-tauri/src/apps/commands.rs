use std::sync::Arc;

use tauri::State;

use super::model::{AppPackage, RemovalPlan, RemovalResult};
use super::{removal, service, system};
use crate::error::{AppResult, run_blocking};
use crate::journal::ChangeJournal;

/// Bu kullanıcıya kurulu hazır uygulamaları listeler. Hiçbir şeyi değiştirmez.
#[tauri::command]
pub async fn list_apps() -> AppResult<Vec<AppPackage>> {
    run_blocking(service::list_apps).await
}

/// Kuru çalıştırma: Seçilen uygulamalardan hangilerinin kaldırılacağını döndürür,
/// hiçbir şeyi değiştirmez.
#[tauri::command]
pub async fn preview_app_removal(family_names: Vec<String>) -> AppResult<RemovalPlan> {
    run_blocking(move || Ok(removal::plan(&service::current_apps()?, &family_names))).await
}

/// Onaylanan uygulamaları bu kullanıcı için kaldırır; her biri önce kayda yazılır.
#[tauri::command]
pub async fn remove_apps(
    journal: State<'_, Arc<ChangeJournal>>,
    family_names: Vec<String>,
) -> AppResult<Vec<RemovalResult>> {
    let journal = Arc::clone(&journal);
    run_blocking(move || {
        let current = service::current_apps()?;
        Ok(removal::execute(
            &current,
            &family_names,
            &journal,
            system::remove_for_current_user,
        ))
    })
    .await
}
