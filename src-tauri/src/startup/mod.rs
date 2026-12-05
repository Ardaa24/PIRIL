//! Başlangıç uygulamaları: Windows açılışında çalışan programları listeleme ve
//! Görev Yöneticisi ile aynı yöntemle (StartupApproved) açıp kapatma.

mod approval;
pub mod commands;
mod location;
mod model;
mod protection;
mod service;

pub use location::StartupLocation;
pub use model::StartupChangeRecord;
