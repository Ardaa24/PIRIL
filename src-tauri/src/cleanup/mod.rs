//! Geçici dosya temizliği: önce tarama (kuru çalıştırma), onaydan sonra silme.

pub mod commands;
mod model;
mod scan;
mod service;
mod target;

#[cfg(test)]
pub use model::CleanupOutcome;
pub use model::{CleanupFinishedRecord, CleanupStartedRecord};
pub use target::CleanupTarget;
