use std::sync::{Arc, Mutex};

use tauri::State;

use super::memory;
use super::model::{MemoryReport, ProcessSort, SystemSnapshot};
use super::service::SystemMonitor;
use crate::error::{AppError, AppResult, run_blocking};

/// Listede gösterilecek en fazla işlem grubu sayısı.
const TOP_PROCESS_LIMIT: usize = 8;

/// Uygulama boyunca yaşayan izleme durumu.
///
/// - `Arc`: Aynı veriyi birden fazla thread'in güvenle paylaşmasını sağlayan referans sayacı.
/// - `Mutex`: Aynı anda yalnızca bir thread'in veriyi değiştirmesine izin veren kilit.
/// - `Option`: Servis ilk ihtiyaç anında oluşturulur (açılışı ve boşta belleği yormamak için).
#[derive(Default)]
pub struct MonitorState(Arc<Mutex<Option<SystemMonitor>>>);

/// Sistemin anlık özetini döndürür. Ölçüm bloklayan bir iş olduğu için arka planda yapılır.
#[tauri::command]
pub async fn system_snapshot(
    state: State<'_, MonitorState>,
    sort: ProcessSort,
) -> AppResult<SystemSnapshot> {
    let shared = Arc::clone(&state.0);

    run_blocking(move || {
        let mut guard = shared.lock().map_err(|_| AppError::StateUnavailable)?;
        let monitor = match guard.as_mut() {
            Some(monitor) => monitor,
            None => guard.insert(SystemMonitor::new()?),
        };
        Ok(monitor.snapshot(sort, TOP_PROCESS_LIMIT))
    })
    .await
}

/// RAM'i hangi programların kullandığını döndürür. Hiçbir şeyi değiştirmez.
#[tauri::command]
pub async fn memory_report() -> AppResult<MemoryReport> {
    run_blocking(memory::report).await
}
