use std::sync::Arc;

use tauri::State;

use super::model::HistoryEntry;
use super::service;
use super::undo::{self, UndoPlan};
use crate::error::{AppResult, run_blocking};
use crate::journal::ChangeJournal;

/// Değişiklik geçmişini en yenisi üstte döndürür. Sadece okur.
#[tauri::command]
pub async fn list_changes(journal: State<'_, Arc<ChangeJournal>>) -> AppResult<Vec<HistoryEntry>> {
    let journal = Arc::clone(&journal);
    run_blocking(move || service::list(&journal)).await
}

/// Kuru çalıştırma: Bir kayıt geri alınırsa ne yazılacağını döndürür, hiçbir şeyi değiştirmez.
/// Arayüz sadece kaydın kimliğini gönderir; değerler kayıt dosyasından yeniden okunur.
#[tauri::command]
pub async fn preview_undo(
    journal: State<'_, Arc<ChangeJournal>>,
    entry_id: usize,
) -> AppResult<UndoPlan> {
    let journal = Arc::clone(&journal);
    run_blocking(move || undo::plan(&journal, entry_id)).await
}

/// Kaldırılan bir uygulamanın Microsoft Store sayfasını açar (dosyaları artık yoksa).
/// Arayüz sadece kayıt kimliğini gönderir; açılacak sayfa kayıttan okunur.
#[tauri::command]
pub async fn open_store_page(
    journal: State<'_, Arc<ChangeJournal>>,
    entry_id: usize,
) -> AppResult<()> {
    let journal = Arc::clone(&journal);
    run_blocking(move || {
        let family_name = undo::removed_app_family(&journal, entry_id)?;
        crate::apps::open_store_page(&family_name)
    })
    .await
}

/// Onaylanan geri almayı uygular ve değişiklik kaydına yazar.
#[tauri::command]
pub async fn apply_undo(journal: State<'_, Arc<ChangeJournal>>, entry_id: usize) -> AppResult<()> {
    let journal = Arc::clone(&journal);
    run_blocking(move || undo::apply(&journal, entry_id)).await
}
