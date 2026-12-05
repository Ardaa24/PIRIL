use std::sync::Arc;

use tauri::State;

use super::model::HistoryEntry;
use super::service;
use crate::error::{AppResult, run_blocking};
use crate::journal::ChangeJournal;

/// Değişiklik geçmişini en yenisi üstte döndürür. Sadece okur.
#[tauri::command]
pub async fn list_changes(journal: State<'_, Arc<ChangeJournal>>) -> AppResult<Vec<HistoryEntry>> {
    let journal = Arc::clone(&journal);
    run_blocking(move || service::list(&journal)).await
}
