//! Hazır uygulamalar: Bu kullanıcıya kurulu Microsoft Store / Appx uygulamalarını listeleme
//! (dokunulmaz ve önerilen listelerle birlikte) ve güvenli kaldırma.

mod catalog;
pub mod commands;
mod model;
mod removal;
mod service;
mod system;

pub use model::{AppRemovalFailedRecord, AppRemovedRecord, RemovalOutcome};
