use serde::{Deserialize, Serialize};

use super::target::CleanupTarget;

/// Kuru çalıştırma sonucu: bir hedefte silinmeye uygun dosyaların özeti.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupCategory {
    pub target: CleanupTarget,
    /// Kullanıcıya gösterilen kök klasör.
    pub path: String,
    pub file_count: u64,
    pub total_bytes: u64,
    /// Yönetici izni gerektiği için şimdilik temizlenemiyor; tarama da yapılmaz.
    pub requires_admin: bool,
}

/// Bir temizlik işleminin sonucu.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupOutcome {
    pub deleted_files: u64,
    pub freed_bytes: u64,
    /// Kullanımda, salt okunur ya da erişilemeyen dosyalar; zorla silinmez.
    pub skipped_files: u64,
}

impl CleanupOutcome {
    pub fn add(&mut self, other: &Self) {
        self.deleted_files += other.deleted_files;
        self.freed_bytes += other.freed_bytes;
        self.skipped_files += other.skipped_files;
    }
}

/// Değişiklik kaydına silmeden ÖNCE yazılan niyet.
/// Geçici dosyalar kalıcı silinir; bu kayıt neyin, hangi kuralla silindiğini belgeler.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupStartedRecord {
    pub targets: Vec<CleanupTarget>,
    pub min_age_hours: u64,
}

/// Silme bittikten sonra yazılan sonuç.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupFinishedRecord {
    pub target: CleanupTarget,
    #[serde(flatten)]
    pub outcome: CleanupOutcome,
}
