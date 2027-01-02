use super::model::{DebloatGroup, DebloatReport};
use super::service;
use crate::error::{AppResult, run_blocking};

/// Kataloğun bir grubunu bu bilgisayardaki durumla listeler. Hiçbir şeyi değiştirmez.
#[tauri::command]
pub async fn list_debloat_items(group: DebloatGroup) -> AppResult<DebloatReport> {
    run_blocking(move || service::list_items(group)).await
}
