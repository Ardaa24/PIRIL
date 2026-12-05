use serde::{Deserialize, Serialize};

use std::path::Path;

use super::approval;
use super::location::{Source, StartupLocation};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupItem {
    /// Konum + değer adı, örn. "userRegistry:OneDrive". Arayüz değişiklik isterken bunu gönderir.
    pub id: String,
    pub name: String,
    pub command: String,
    pub location: StartupLocation,
    pub enabled: bool,
    /// Doluysa öğe değiştirilemez; nedeni burada yazar.
    pub lock: Option<LockReason>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LockReason {
    /// Dokunulmaz listede.
    Protected,
    /// Tüm kullanıcılara ait; değiştirmek için yönetici izni gerekir.
    RequiresAdmin,
}

/// Kuru çalıştırma sonucu: Değişiklik yapılırsa tam olarak ne yazılacağı.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangePlan {
    pub item_id: String,
    pub item_name: String,
    pub enable: bool,
    pub registry_path: String,
    pub value_name: String,
    pub current_value_hex: Option<String>,
    pub new_value_hex: String,
}

/// Değişiklik kaydına (journal) yazılan ayrıntı. Geri Al için önceki değeri de saklar.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupChangeRecord {
    pub location: StartupLocation,
    pub registry_path: String,
    pub value_name: String,
    /// Değişiklikten önceki değer; hiç yoksa `null`.
    pub before_hex: Option<String>,
    /// Değişiklikten sonraki değer; `null` ise değer silinmiştir (Geri Al bunu yapabilir).
    pub after_hex: Option<String>,
}

impl StartupChangeRecord {
    /// Değişiklikten sonra öğe açık mı? Değer yoksa ya da okunamıyorsa Windows gibi "açık" sayılır.
    pub fn enabled_after(&self) -> bool {
        approval::is_enabled(
            self.after_hex
                .as_deref()
                .and_then(approval::from_hex)
                .as_deref(),
        )
    }

    /// Kullanıcıya gösterilecek ad: Başlangıç klasöründeki dosyalarda uzantı atılır
    /// (listedeki adla aynı olsun diye).
    pub fn display_name(&self) -> String {
        match self.location.source() {
            Source::Folder { .. } => Path::new(&self.value_name).file_stem().map_or_else(
                || self.value_name.clone(),
                |stem| stem.to_string_lossy().into_owned(),
            ),
            Source::Registry(_) => self.value_name.clone(),
        }
    }
}
