//! Yönetici olarak başlatılan kopyanın tek görevi: geri yükleme noktası oluşturup çıkmak.
//! Pencere açmaz, Tauri'yi hiç başlatmaz; sonucu çıkış koduyla bildirir.

use super::model::RestorePointOutcome;
use super::system::{self, SetPointError};

/// Ana uygulamanın yönetici kopyasını başlatırken verdiği tek argüman.
/// Serbest metin kabul edilmez: kopya ne yapacağını argümandan değil, koddan bilir.
pub const ARG: &str = "--restore-point";
pub const DESCRIPTION: &str = "Pırıl: elle oluşturulan nokta";

pub fn run() -> RestorePointOutcome {
    if system::init_com().is_err() {
        return RestorePointOutcome::Failed;
    }

    let before = system::newest_sequence();
    if let Err(error) = system::set_restore_point(DESCRIPTION) {
        return match error {
            SetPointError::ProtectionDisabled => RestorePointOutcome::ProtectionDisabled,
            SetPointError::Other => RestorePointOutcome::Failed,
        };
    }
    let after = system::newest_sequence();

    match (before, after) {
        (Ok(before), Ok(Some(after))) if before.is_none_or(|before| after > before) => {
            RestorePointOutcome::Created
        }
        (Ok(Some(before)), Ok(Some(after))) if before == after => {
            RestorePointOutcome::SkippedRecent
        }
        _ => RestorePointOutcome::Unverified,
    }
}
