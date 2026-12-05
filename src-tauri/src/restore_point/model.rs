use serde::{Deserialize, Serialize};

/// Geri yükleme noktası isteğinin sonucu. Yönetici kopyası bunu çıkış koduyla bildirir.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RestorePointOutcome {
    /// Yeni nokta oluştu (WMI ile doğrulandı).
    Created,
    /// Windows, son 24 saatte nokta oluşturulduğu için yenisini atladı.
    SkippedRecent,
    /// Sistem Koruması (System Restore) kapalı.
    ProtectionDisabled,
    /// Windows isteği kabul etti ama yeni nokta doğrulanamadı.
    Unverified,
    /// Kullanıcı UAC onayını vermedi; hiçbir şey çalışmadı.
    Declined,
    Failed,
}

impl RestorePointOutcome {
    /// Yönetici kopyasının çıkış kodu. Tek yerde tanımlı ki iki taraf ayrışmasın.
    pub fn exit_code(self) -> u32 {
        match self {
            Self::Created => 0,
            Self::Failed => 1,
            Self::SkippedRecent => 10,
            Self::ProtectionDisabled => 11,
            Self::Unverified => 12,
            Self::Declined => 13,
        }
    }

    pub fn from_exit_code(code: u32) -> Self {
        [
            Self::Created,
            Self::SkippedRecent,
            Self::ProtectionDisabled,
            Self::Unverified,
            Self::Declined,
        ]
        .into_iter()
        .find(|outcome| outcome.exit_code() == code)
        .unwrap_or(Self::Failed)
    }
}

/// Değişiklik kaydına yazılan bilgi.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestorePointRecord {
    pub description: String,
}

#[cfg(test)]
mod tests {
    use super::RestorePointOutcome;

    #[test]
    fn exit_codes_round_trip_and_unknown_means_failed() {
        for outcome in [
            RestorePointOutcome::Created,
            RestorePointOutcome::SkippedRecent,
            RestorePointOutcome::ProtectionDisabled,
            RestorePointOutcome::Unverified,
            RestorePointOutcome::Declined,
            RestorePointOutcome::Failed,
        ] {
            assert_eq!(
                RestorePointOutcome::from_exit_code(outcome.exit_code()),
                outcome
            );
        }
        assert_eq!(
            RestorePointOutcome::from_exit_code(0xC000_0005),
            RestorePointOutcome::Failed
        );
    }
}
