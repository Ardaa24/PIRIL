//! Değişiklik geçmişi: Kayıt dosyasını okunur olaylara çevirir, Geri Al'ı yönetir.

pub mod commands;
mod model;
mod service;
mod undo;

pub use undo::was_applied;
