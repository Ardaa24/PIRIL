//! Windows servisleri: Win32 servislerini listeleme (katalog ve dokunulmaz listeyle
//! birlikte) ve yönetici onayıyla başlangıç türünü değiştirme. Sürücüler listeye girmez.

mod catalog;
mod change;
pub mod commands;
mod elevated;
mod image_path;
mod model;
mod request;
mod restore;
mod service;
mod system;

pub use elevated::{run_change as run_change_task, run_restore as run_restore_task};
pub use model::{
    ServiceChangeFailedRecord, ServiceChangeOutcome, ServiceStartTypeRecord, StartType,
};
pub use restore::{apply as restore_service, plan as plan_service_restore};
