//! Kayda yazılabilen değişiklik türleri. Yazan ve okuyan aynı tanımı kullanır;
//! böylece kayıt biçimi tek bir yerde durur ve iki taraf birbirinden kopamaz.

use serde::{Deserialize, Serialize};

use crate::apps::{
    AppRemovalFailedRecord, AppRemovedRecord, AppRestoreFailedRecord, AppRestoredRecord,
};
use crate::cleanup::{CleanupFinishedRecord, CleanupStartedRecord};
use crate::debloat::{DebloatChangeFailedRecord, DebloatChangeRecord};
use crate::performance::{PerformanceChangeFailedRecord, SettingChange};
use crate::restore_point::RestorePointRecord;
use crate::services::{ServiceChangeFailedRecord, ServiceStartTypeRecord};
use crate::startup::StartupChangeRecord;

/// JSON'da `{"kind": "startup.setEnabled", "change": {...}}` biçiminde durur
/// (serde'nin "adjacently tagged" gösterimi: tür adı ve içerik yan yana iki alan).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", content = "change")]
pub enum JournalChange {
    #[serde(rename = "startup.setEnabled")]
    StartupSetEnabled(StartupChangeRecord),
    #[serde(rename = "cleanup.started")]
    CleanupStarted(CleanupStartedRecord),
    #[serde(rename = "cleanup.finished")]
    CleanupFinished(CleanupFinishedRecord),
    #[serde(rename = "restorePoint.created")]
    RestorePointCreated(RestorePointRecord),
    #[serde(rename = "apps.removed")]
    AppRemoved(AppRemovedRecord),
    #[serde(rename = "apps.removalFailed")]
    AppRemovalFailed(AppRemovalFailedRecord),
    #[serde(rename = "apps.restored")]
    AppRestored(AppRestoredRecord),
    #[serde(rename = "apps.restoreFailed")]
    AppRestoreFailed(AppRestoreFailedRecord),
    #[serde(rename = "services.startTypeChanged")]
    ServiceStartTypeChanged(ServiceStartTypeRecord),
    #[serde(rename = "services.startTypeChangeFailed")]
    ServiceChangeFailed(ServiceChangeFailedRecord),
    #[serde(rename = "debloat.changed")]
    DebloatChanged(DebloatChangeRecord),
    #[serde(rename = "debloat.changeFailed")]
    DebloatChangeFailed(DebloatChangeFailedRecord),
    #[serde(rename = "performance.changed")]
    PerformanceChanged(SettingChange),
    #[serde(rename = "performance.changeFailed")]
    PerformanceChangeFailed(PerformanceChangeFailedRecord),
    /// Bu sürümün tanımadığı tür (örn. daha yeni bir Pırıl'ın yazdığı). Asla yazılmaz;
    /// okurken `JournalEntry::parse` üretir.
    #[serde(skip)]
    Unknown,
}

impl JournalChange {
    /// Açılış süresini ya da boştaki kullanımı değiştirebilir mi? Tanınmayan tür, yanlış bir
    /// kazanç göstermemek için "evet" sayılır.
    pub fn may_affect_performance(&self) -> bool {
        match self {
            Self::StartupSetEnabled(_)
            | Self::AppRemoved(_)
            | Self::AppRestored(_)
            | Self::ServiceStartTypeChanged(_)
            | Self::DebloatChanged(_)
            | Self::PerformanceChanged(_)
            | Self::Unknown => true,
            Self::CleanupStarted(_)
            | Self::CleanupFinished(_)
            | Self::RestorePointCreated(_)
            | Self::AppRemovalFailed(_)
            | Self::AppRestoreFailed(_)
            | Self::ServiceChangeFailed(_)
            | Self::DebloatChangeFailed(_)
            | Self::PerformanceChangeFailed(_) => false,
        }
    }
}

/// Kayıt dosyasındaki bir satır.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalEntry {
    pub timestamp_ms: u64,
    #[serde(flatten)]
    pub change: JournalChange,
    /// Bu kayıt, başka bir kaydı geri alıyorsa o kaydın kimliği.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub undo_of: Option<usize>,
}

/// Tanınmayan satırlardan kurtarılabilen en az bilgi.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EntryHeader {
    timestamp_ms: u64,
    #[allow(dead_code)] // Sadece "bir türü var mı" diye bakılır.
    kind: String,
}

impl JournalEntry {
    /// Bir satırı çözer. Tür tanınmıyorsa ama satır sağlamsa `Unknown` döner;
    /// satır hiç çözülemiyorsa `None`.
    pub fn parse(line: &[u8]) -> Option<Self> {
        if let Ok(entry) = serde_json::from_slice(line) {
            return Some(entry);
        }
        let header: EntryHeader = serde_json::from_slice(line).ok()?;
        Some(Self {
            timestamp_ms: header.timestamp_ms,
            change: JournalChange::Unknown,
            undo_of: None,
        })
    }
}
