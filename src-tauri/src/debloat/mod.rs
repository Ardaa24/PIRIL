//! Windows'u yalınlaştırma: öneri ayarları, telemetri görevleri ve isteğe bağlı özellikler.
//! Microsoft'un belgelemediği yöntemler bilerek eklenmez.

mod catalog;
mod change;
pub mod commands;
mod features;
mod model;
mod restore;
mod service;
mod suggestions;
mod tasks;

pub use model::{
    DebloatChangeFailedRecord, DebloatChangeRecord, DebloatOutcome, SwitchState, ValueChange,
};
pub use restore::{apply as restore_debloat, plan as plan_debloat_restore};
