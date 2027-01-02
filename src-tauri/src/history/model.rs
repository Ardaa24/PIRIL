use serde::Serialize;

use crate::apps::RemovalOutcome;
use crate::cleanup::CleanupTarget;
use crate::debloat::{DebloatGroup, DebloatOutcome, SwitchState};
use crate::performance::{PerformanceOutcome, Setting, SettingValue};
use crate::services::{ServiceChangeOutcome, StartType};
use crate::startup::StartupLocation;

/// Geçmiş ekranının gösterdiği olay. Kayıt biçiminden bağımsızdır: Arayüz, kayıt
/// dosyasının iç yapısını bilmek zorunda kalmaz.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum HistoryEvent {
    StartupToggled {
        name: String,
        location: StartupLocation,
        enabled: bool,
    },
    CleanupStarted {
        targets: Vec<CleanupTarget>,
    },
    CleanupFinished {
        target: CleanupTarget,
        deleted_files: u64,
        freed_bytes: u64,
        skipped_files: u64,
    },
    RestorePointCreated {
        description: String,
    },
    AppRemoved {
        display_name: String,
        publisher: String,
        version: String,
    },
    AppRemovalFailed {
        display_name: String,
        outcome: RemovalOutcome,
        message: Option<String>,
    },
    AppRestored {
        display_name: String,
    },
    AppRestoreFailed {
        display_name: String,
        message: String,
    },
    ServiceStartTypeChanged {
        display_name: String,
        before: StartType,
        after: StartType,
    },
    ServiceChangeFailed {
        display_name: String,
        outcome: ServiceChangeOutcome,
        message: Option<String>,
    },
    DebloatChanged {
        name: String,
        group: DebloatGroup,
        state: SwitchState,
    },
    DebloatChangeFailed {
        name: String,
        outcome: DebloatOutcome,
        message: Option<String>,
    },
    PerformanceChanged {
        setting: Setting,
        before: SettingValue,
        after: SettingValue,
    },
    PerformanceChangeFailed {
        setting: Setting,
        outcome: PerformanceOutcome,
        message: Option<String>,
    },
    /// Bu sürümün tanımadığı bir kayıt türü.
    Unknown,
    /// Satır bozuk; okunamadı.
    Unreadable,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    /// Kayıt dosyasındaki satır sırası; Geri Al bu kimlikle çalışır.
    pub id: usize,
    pub timestamp_ms: Option<u64>,
    #[serde(flatten)]
    pub event: HistoryEvent,
    /// Bu kayıt başka bir kaydı geri aldıysa onun kimliği.
    pub undo_of: Option<usize>,
    /// Bu kayıt daha sonra geri alındıysa, geri alan kaydın kimliği.
    pub undone_by: Option<usize>,
    /// Kurallara göre Geri Al düğmesi gösterilebilir mi? (Çakışma, onay anında denetlenir.)
    pub undoable: bool,
    /// Kayıt önceden yazıldı ama değişiklik gerçekleşmedi (UAC reddi, hata).
    pub not_applied: bool,
}
