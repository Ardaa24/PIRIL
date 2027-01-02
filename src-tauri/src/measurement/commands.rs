use std::sync::Arc;

use tauri::State;

use super::model::{MeasurementReport, Phase};
use super::service;
use super::store::MeasurementStore;
use crate::error::{AppResult, run_blocking};
use crate::journal::ChangeJournal;

/// Kayıtlı ölçümleri ve karşılaştırmayı döndürür; yeni ölçüm almaz.
#[tauri::command]
pub async fn measurement_report(
    store: State<'_, Arc<MeasurementStore>>,
    journal: State<'_, Arc<ChangeJournal>>,
) -> AppResult<MeasurementReport> {
    let (store, journal) = (Arc::clone(&store), Arc::clone(&journal));
    run_blocking(move || service::report(&store, &journal)).await
}

/// Yaklaşık 30 saniye boyunca salt okunur ölçüm alır ve bu bilgisayarda saklar.
#[tauri::command]
pub async fn take_measurement(
    store: State<'_, Arc<MeasurementStore>>,
    journal: State<'_, Arc<ChangeJournal>>,
    phase: Phase,
) -> AppResult<MeasurementReport> {
    let (store, journal) = (Arc::clone(&store), Arc::clone(&journal));
    run_blocking(move || service::take(phase, &store, &journal)).await
}
