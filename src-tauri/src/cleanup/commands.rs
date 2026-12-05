use std::sync::Arc;

use tauri::State;

use super::model::{CleanupCategory, CleanupOutcome};
use super::service;
use super::target::CleanupTarget;
use crate::error::{AppResult, run_blocking};
use crate::journal::ChangeJournal;

/// Kuru çalıştırma: Bir hedefte silinmeye uygun dosyaların sayısını ve boyutunu döndürür.
#[tauri::command]
pub async fn scan_cleanup(target: CleanupTarget) -> AppResult<CleanupCategory> {
    run_blocking(move || service::scan(target)).await
}

/// Onaylanan hedefleri temizler ve değişiklik kaydına yazar.
/// Arayüz yol gönderemez, sadece bilinen hedef adlarını gönderebilir.
#[tauri::command]
pub async fn run_cleanup(
    journal: State<'_, Arc<ChangeJournal>>,
    targets: Vec<CleanupTarget>,
) -> AppResult<CleanupOutcome> {
    let journal = Arc::clone(&journal);
    run_blocking(move || service::clean(&targets, &journal)).await
}
