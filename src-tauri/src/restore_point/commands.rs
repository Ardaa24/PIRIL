use std::sync::Arc;

use tauri::State;

use super::model::RestorePointOutcome;
use super::service;
use crate::error::{AppResult, run_blocking};
use crate::journal::ChangeJournal;

/// Windows geri yükleme noktası oluşturur. UAC onayı ister; reddedilirse hiçbir şey olmaz.
#[tauri::command]
pub async fn create_restore_point(
    journal: State<'_, Arc<ChangeJournal>>,
) -> AppResult<RestorePointOutcome> {
    let journal = Arc::clone(&journal);
    run_blocking(move || service::create(&journal)).await
}
