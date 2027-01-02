//! Windows'u yalınlaştırma: öneri ayarları, Edge'in arka plan izinleri, telemetri görevleri ve
//! isteğe bağlı özellikler.
//! Microsoft'un belgelemediği yöntemler bilerek eklenmez.

mod catalog;
mod change;
pub mod commands;
mod dism;
mod edge;
mod elevated;
mod exit_code;
mod features;
mod machine;
mod model;
mod onedrive;
mod restore;
mod service;
mod suggestions;
mod tasks;

pub use elevated::{run_turn_off as run_turn_off_task, run_turn_on as run_turn_on_task};
pub use model::{
    DebloatChangeFailedRecord, DebloatChangeRecord, DebloatGroup, DebloatOutcome, Reversibility,
    SwitchState, ValueChange,
};
pub use restore::{apply as restore_debloat, plan as plan_debloat_restore};
