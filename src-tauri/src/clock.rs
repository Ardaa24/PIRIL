//! Ortak zaman yardımcısı.

use std::time::{SystemTime, UNIX_EPOCH};

/// Şu an, Unix zamanı (1970) başlangıcından beri geçen milisaniye olarak.
pub fn unix_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as u64)
}
