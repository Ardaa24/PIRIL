//! Başlangıç uygulamaları: Windows açılışında çalışan programları listeleme ve
//! Görev Yöneticisi ile aynı yöntemle (StartupApproved) açıp kapatma.

mod approval;
pub mod commands;
mod location;
mod model;
mod protection;
mod service;

pub use location::StartupLocation;
pub use model::StartupChangeRecord;
pub use service::{enabled_count, read_approval, restore_approval};

/// Kayıt dosyasındaki onaltılık metni baytlara çevirir (Geri Al için).
pub fn approval_bytes(hex: &str) -> Option<Vec<u8>> {
    approval::from_hex(hex)
}

/// Baytları kayıt dosyasındaki onaltılık biçime çevirir.
pub fn approval_hex(bytes: &[u8]) -> String {
    approval::to_hex(bytes)
}
