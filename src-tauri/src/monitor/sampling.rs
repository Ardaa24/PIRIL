//! Kısa süreli örnekleme: önce/sonra ölçümünün kullandığı bellek ve işlem sayısı.

use std::time::Duration;

use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

use super::service::IDLE_PROCESS_ID;
use crate::error::AppResult;

/// Bir andaki kullanım.
#[derive(Debug, Clone, Copy)]
pub struct UsageSample {
    pub memory_used_bytes: u64,
    pub process_count: u64,
}

/// `interval` aralıklarla `count` örnek alır. Bloklar; arka plan thread'inde çağrılmalıdır.
pub fn sample_usage(count: usize, interval: Duration) -> AppResult<Vec<UsageSample>> {
    let mut system = System::new()?;
    let mut samples = Vec::with_capacity(count);
    for index in 0..count {
        if index > 0 {
            std::thread::sleep(interval);
        }
        system.refresh_memory();
        // Yalnızca sayı gerektiği için süreçlerin hiçbir ayrıntısı okunmaz.
        system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing(),
        );
        samples.push(UsageSample {
            memory_used_bytes: system.used_memory(),
            process_count: system
                .processes()
                .keys()
                .filter(|pid| pid.as_u32() != IDLE_PROCESS_ID)
                .count() as u64,
        });
    }
    Ok(samples)
}
