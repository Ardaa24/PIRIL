//! Yönetici görevleri. Pırıl yönetici olarak çalışmaz; yönetici izni isteyen bir iş için
//! kendi exe'sini UAC onayıyla, belirli bir görev argümanıyla yeniden başlatır. O kopya
//! pencere açmadan görevi yapıp çıkar.

mod launcher;
mod task;

pub use launcher::{Launch, run_elevated};
pub use task::Task;
