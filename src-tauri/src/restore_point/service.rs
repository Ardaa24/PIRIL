use std::time::Duration;

use super::elevated;
use super::launcher::{Launch, run_elevated};
use super::model::{RestorePointOutcome, RestorePointRecord};
use crate::error::AppResult;
use crate::journal::{ChangeJournal, JournalChange};

/// Nokta oluşturmak disk yoğunluğuna göre bir dakikayı geçebilir; sonsuza kadar beklenmez.
const ELEVATED_TIMEOUT: Duration = Duration::from_secs(10 * 60);

/// Geri yükleme noktası ister. Adım 8-9'daki riskli işlemler de bunu çağıracak.
/// Ana uygulama yönetici olmadan çalışmaya devam eder; sadece bu iş için UAC onayı istenir.
pub fn create(journal: &ChangeJournal) -> AppResult<RestorePointOutcome> {
    let outcome = match run_elevated(elevated::ARG, ELEVATED_TIMEOUT)? {
        Launch::Declined => RestorePointOutcome::Declined,
        Launch::Exited(code) => RestorePointOutcome::from_exit_code(code),
    };

    // Nokta bir güvencedir, geri alınacak bir değişiklik değil; bu yüzden sonradan,
    // sadece gerçekten oluştuysa kayda yazılır.
    if outcome == RestorePointOutcome::Created {
        journal.record(JournalChange::RestorePointCreated(RestorePointRecord {
            description: elevated::DESCRIPTION.to_owned(),
        }))?;
    }
    Ok(outcome)
}
