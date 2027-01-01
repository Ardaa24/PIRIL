//! Windows sistem geri yükleme noktası.
//!
//! Pırıl yönetici olarak çalışmaz. Nokta oluşturmak yönetici izni istediği için Pırıl,
//! kendi exe'sini UAC onayıyla yeniden başlatır (bkz. `elevation`).
//! O kopya pencere açmadan noktayı oluşturur ve sonucu çıkış koduyla bildirir.

pub mod commands;
mod elevated;
mod model;
mod service;
mod system;

pub use model::RestorePointRecord;

/// Yönetici kopyasında çalışır: Noktayı oluşturur ve çıkış kodunu döndürür.
pub fn run_elevated_task() -> u32 {
    elevated::run().exit_code()
}
