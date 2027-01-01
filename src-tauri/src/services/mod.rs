//! Windows servisleri: Win32 servislerini listeleme (katalog ve dokunulmaz listeyle
//! birlikte) ve yönetici onayıyla başlangıç türünü değiştirme. Sürücüler listeye girmez.

mod catalog;
mod change;
pub mod commands;
mod elevated;
mod image_path;
mod model;
mod request;
mod service;
mod system;

pub use elevated::run as run_elevated_task;
pub use model::{
    ServiceChangeFailedRecord, ServiceChangeOutcome, ServiceStartTypeRecord, StartType,
};
