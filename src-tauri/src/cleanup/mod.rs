//! Geçici dosya temizliği: önce tarama (kuru çalıştırma), onaydan sonra silme.

pub mod commands;
mod model;
mod scan;
mod service;
mod target;

pub use model::{CleanupFinishedRecord, CleanupOutcome, CleanupStartedRecord};
pub use target::CleanupTarget;
