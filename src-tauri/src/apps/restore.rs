//! Kaldırılan bir uygulamayı geri getirme (Geçmiş ekranındaki Geri Al).
//!
//! Hazır gelen uygulamaların dosyaları genelde bilgisayarda kalır (sistem geneli kayıt ya da
//! başka bir kullanıcı). O zaman paket internete çıkmadan yeniden kaydedilir. Dosyalar yoksa
//! Pırıl bunu söyler; kullanıcı isterse Microsoft Store sayfasını açar.

use std::path::Path;

use serde::Serialize;

use super::model::{AppRemovedRecord, AppRestoreFailedRecord, AppRestoredRecord};
use super::system;
use crate::error::{AppError, AppResult};
use crate::journal::{ChangeJournal, JournalChange};

/// Kuru çalıştırma sonucu.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppRestorePlan {
    pub display_name: String,
    pub publisher: String,
    pub version: String,
    pub family_name: String,
    /// Paketin dosyaları kaldırma anındaki yerinde duruyor mu? Durmuyorsa yeniden kayıt
    /// büyük olasılıkla başarısız olur; Store'dan kurmak gerekir.
    pub files_present: bool,
    pub from_store: bool,
}

/// Paket klasöründe bildirim dosyası (manifest) var mı?
fn files_present(record: &AppRemovedRecord) -> bool {
    record
        .install_location
        .as_deref()
        .is_some_and(|location| Path::new(location).join("AppxManifest.xml").is_file())
}

/// Geri almadan önce sistemin durumunu denetler: Uygulama zaten kuruluysa geri almaya
/// gerek yoktur (başka biri kurmuş olabilir; ezmeyelim).
pub fn plan(record: &AppRemovedRecord) -> AppResult<AppRestorePlan> {
    if system::is_installed_for_user(&record.family_name)? {
        return Err(AppError::AlreadyInstalled);
    }
    Ok(AppRestorePlan {
        display_name: record.display_name.clone(),
        publisher: record.publisher.clone(),
        version: record.version.clone(),
        family_name: record.family_name.clone(),
        files_present: files_present(record),
        from_store: record.from_store,
    })
}

/// Geri almayı uygular: Önce `apps.restored` kaydı (asıl kayda bağlı) yazılır, sonra paket
/// yeniden kaydedilir. Başarısız olursa `apps.restoreFailed` bu denemeyi geri alır.
pub fn apply(journal: &ChangeJournal, id: usize, record: &AppRemovedRecord) -> AppResult<()> {
    let plan = plan(record)?;
    if !plan.files_present {
        return Err(AppError::PackageFilesMissing);
    }

    let attempt = journal.record_undo(
        id,
        JournalChange::AppRestored(AppRestoredRecord {
            family_name: record.family_name.clone(),
            display_name: record.display_name.clone(),
        }),
    )?;

    system::register_by_family_name(&record.family_name).inspect_err(|error| {
        let _ = journal.record_undo(
            attempt,
            JournalChange::AppRestoreFailed(AppRestoreFailedRecord {
                family_name: record.family_name.clone(),
                display_name: record.display_name.clone(),
                message: error.to_string(),
            }),
        );
    })
}
