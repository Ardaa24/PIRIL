use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Temizlenebilecek geçici dosya konumları.
///
/// Arayüz sadece bu adları gönderebilir; yol her zaman burada, sistemden hesaplanır.
/// Böylece arayüzden gelen bir değerle rastgele bir klasör silinemez.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CleanupTarget {
    /// Kullanıcının geçici klasörü (%TEMP%).
    UserTemp,
    /// Windows'un geçici klasörü; yazmak için yönetici izni gerekir.
    WindowsTemp,
    /// Windows Hata Bildirimi'nin gönderilmiş/bekleyen raporları.
    ErrorReports,
    /// Çöken uygulamaların bellek dökümleri.
    CrashDumps,
}

impl CleanupTarget {
    pub const ALL: [Self; 4] = [
        Self::UserTemp,
        Self::WindowsTemp,
        Self::ErrorReports,
        Self::CrashDumps,
    ];

    /// Hedefin kök klasörü. Ortam değişkeni yoksa `None`.
    pub fn root(self) -> Option<PathBuf> {
        match self {
            Self::UserTemp => Some(std::env::temp_dir()),
            Self::WindowsTemp => env_path("SystemRoot").map(|root| root.join("Temp")),
            Self::ErrorReports => {
                env_path("LOCALAPPDATA").map(|root| root.join(r"Microsoft\Windows\WER"))
            }
            Self::CrashDumps => env_path("LOCALAPPDATA").map(|root| root.join("CrashDumps")),
        }
    }

    /// Pırıl yönetici olarak çalışmadığı için tüm kullanıcılara ait konumlar şimdilik kilitli.
    pub fn requires_admin(self) -> bool {
        matches!(self, Self::WindowsTemp)
    }
}

fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::CleanupTarget;

    #[test]
    fn every_user_target_has_an_absolute_root() {
        for target in CleanupTarget::ALL {
            let root = target.root().expect("Windows'ta ortam değişkeni olmalı");
            assert!(root.is_absolute(), "{target:?} kökü mutlak değil");
        }
    }

    #[test]
    fn only_windows_temp_requires_admin() {
        let locked: Vec<_> = CleanupTarget::ALL
            .into_iter()
            .filter(|target| target.requires_admin())
            .collect();
        assert_eq!(locked, [CleanupTarget::WindowsTemp]);
    }
}
