use std::sync::{Arc, Mutex};

use tauri::State;

use super::model::{ProcessSort, SystemSnapshot};
use super::service::SystemMonitor;
use crate::error::{AppError, AppResult};

/// Listede gösterilecek en fazla işlem grubu sayısı.
const TOP_PROCESS_LIMIT: usize = 8;

/// Uygulama boyunca yaşayan izleme durumu.
///
/// - `Arc`: Aynı veriyi birden fazla thread'in güvenle paylaşmasını sağlayan referans sayacı.
/// - `Mutex`: Aynı anda yalnızca bir thread'in veriyi değiştirmesine izin veren kilit.
/// - `Option`: Servis ilk ihtiyaç anında oluşturulur (açılışı ve boşta belleği yormamak için).
#[derive(Default)]
pub struct MonitorState(Arc<Mutex<Option<SystemMonitor>>>);

/// Sistemin anlık özetini döndürür.
///
/// `async` komut, Tauri'nin ana thread'ini bloklamaz. Asıl ölçüm ise bloklayan bir iş
/// olduğu için `spawn_blocking` ile ayrı bir thread'de yapılır; böylece arayüz donmaz.
#[tauri::command]
pub async fn system_snapshot(
    state: State<'_, MonitorState>,
    sort: ProcessSort,
) -> AppResult<SystemSnapshot> {
    let shared = Arc::clone(&state.0);

    tauri::async_runtime::spawn_blocking(move || {
        let mut guard = shared.lock().map_err(|_| AppError::StateUnavailable)?;
        let monitor = match guard.as_mut() {
            Some(monitor) => monitor,
            None => guard.insert(SystemMonitor::new()?),
        };
        Ok(monitor.snapshot(sort, TOP_PROCESS_LIMIT))
    })
    .await
    .map_err(|_| AppError::BackgroundTask)?
}
