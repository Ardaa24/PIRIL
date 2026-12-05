//! Windows sistem geri yükleme noktası.
//!
//! Pırıl yönetici olarak çalışmaz. Nokta oluşturmak yönetici izni istediği için Pırıl,
//! kendi exe'sini tek bir sabit argümanla (`--restore-point`) UAC onayıyla yeniden başlatır.
//! O kopya pencere açmadan noktayı oluşturur ve sonucu çıkış koduyla bildirir.

pub mod commands;
mod elevated;
mod launcher;
mod model;
mod service;
mod system;

pub use model::RestorePointRecord;

/// Program yönetici kopyası olarak başlatıldıysa görevi çalıştırır ve çıkış kodunu döndürür.
/// Normal açılışta `None` döner ve uygulama her zamanki gibi başlar.
pub fn run_elevated_task(args: &[String]) -> Option<u32> {
    match args {
        [only] if only == elevated::ARG => Some(elevated::run().exit_code()),
        _ => None,
    }
}
