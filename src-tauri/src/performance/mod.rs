//! Windows'un performans ve oyun ayarları: güç modu, görsel efektler, Oyun Modu, oyun kaydı.
//! Microsoft'un yalnızca okumak için belgelediği ayarlar gösterilir, değiştirilmez.

mod change;
pub mod commands;
mod gaming;
mod machine;
mod model;
mod power;
mod registry;
mod service;
mod visual;

pub use change::{plan_restore as plan_performance_restore, restore as restore_performance};
pub use model::{
    PerformanceChangeFailedRecord, PerformanceOutcome, Setting, SettingChange, SettingValue,
};
