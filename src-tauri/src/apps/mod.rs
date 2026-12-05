//! Hazır uygulamalar: Bu kullanıcıya kurulu Microsoft Store / Appx uygulamalarını listeleme
//! (dokunulmaz ve önerilen listelerle birlikte), güvenli kaldırma ve geri getirme.

mod catalog;
pub mod commands;
mod model;
mod removal;
mod restore;
mod service;
mod system;

pub use model::{
    AppRemovalFailedRecord, AppRemovedRecord, AppRestoreFailedRecord, AppRestoredRecord,
    RemovalOutcome,
};
pub use restore::{apply as restore_app, plan as plan_app_restore};
pub use system::open_store_page;
