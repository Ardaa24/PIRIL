//! Geri Al: Kayıttaki bir başlangıç, servis, yalınlaştırma ya da performans değişikliğini geri
//! döndürür ya da kaldırılan bir hazır uygulamayı geri getirir.
//!
//! Kurallar (sıra önemli, ilk uyan neden gösterilir):
//! 1. Sadece başlangıç aç/kapat, uygulama kaldırma, servis başlangıç türü, yalınlaştırma ve
//!    performans ayarı kayıtları geri alınır; temizlik geri alınamaz.
//! 2. Geri alma kaydının kendisi geri alınmaz (yığın gibi: son yapılan önce geri alınır).
//! 3. Zaten geri alınmış kayıt tekrar geri alınmaz. Başarısız olan bir geri alma denemesi
//!    (kendisi de "geri alınmış" sayılan) bu kuralı tetiklemez.
//! 4. Gerçekleşmemiş bir değişiklik (sonrasında `...Failed` kaydı var)
//!    geri alınmaz.
//! 5. Aynı ayarda / aynı uygulamada daha yeni ve hâlâ geçerli bir değişiklik varsa önce o
//!    geri alınmalıdır.
//! 6. Sistemin güncel durumu denetlenir: Kayıt defterindeki değer değişikliğin yazdığıyla
//!    aynı olmalı; servis hâlâ değişikliğin bıraktığı türde olmalı; kaldırılan uygulama şu an
//!    kurulu olmamalı (çakışma / gereksiz).

use serde::Serialize;

use crate::apps::{AppRemovedRecord, plan_app_restore, restore_app};
use crate::debloat::{
    DebloatChangeRecord, DebloatGroup, Reversibility, ValueChange, plan_debloat_restore,
    restore_debloat,
};
use crate::error::{AppError, AppResult};
use crate::journal::{ChangeJournal, JournalChange, JournalEntry, StoredEntry};
use crate::performance::{
    Setting, SettingChange, SettingValue, plan_performance_restore, restore_performance,
};
use crate::services::{ServiceStartTypeRecord, StartType, plan_service_restore, restore_service};
use crate::startup::{
    StartupChangeRecord, approval_bytes, approval_hex, read_approval, restore_approval,
};

/// Kuru çalıştırma sonucu: Geri alınırsa tam olarak ne olacağı.
#[derive(Debug, Clone, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum UndoPlan {
    /// Kayıt defterine ne yazılacağı.
    Startup {
        entry_id: usize,
        item_name: String,
        /// Geri alındıktan sonra öğe açılışta başlayacak mı?
        enabled_after: bool,
        registry_path: String,
        value_name: String,
        current_value_hex: Option<String>,
        /// `None`: değer silinecek (Windows bunu "açık" sayar).
        restore_value_hex: Option<String>,
    },
    /// Hangi uygulamanın yeniden kaydedileceği.
    AppRestore {
        entry_id: usize,
        display_name: String,
        publisher: String,
        version: String,
        /// Dosyalar yoksa geri alma yapılamaz; arayüz Store seçeneğini sunar.
        files_present: bool,
        from_store: bool,
    },
    /// Servisin hangi başlangıç türüne döneceği. Uygulanırken yönetici onayı istenir.
    Service {
        entry_id: usize,
        display_name: String,
        name: String,
        current: StartType,
        restore: StartType,
    },
    /// Hangi öğenin yeniden açılacağı; önerilerde hangi değerlere dönüleceği. Öneriler
    /// dışında yönetici onayı istenir.
    Debloat {
        entry_id: usize,
        name: &'static str,
        group: DebloatGroup,
        location: &'static str,
        reversibility: Reversibility,
        values: Vec<ValueChange>,
    },
    /// Ayarın hangi değere döneceği. Yönetici onayı gerekmez.
    Performance {
        entry_id: usize,
        setting: Setting,
        current: SettingValue,
        restore: SettingValue,
    },
}

/// Geri alınabilecek kayıt türleri.
enum Target<'a> {
    Startup(&'a StartupChangeRecord),
    App(&'a AppRemovedRecord),
    Service(&'a ServiceStartTypeRecord),
    Debloat(&'a DebloatChangeRecord),
    Performance(&'a SettingChange),
}

/// Bir kaydın, sisteme bakmadan, kurallara göre geri alınabilir olup olmadığı.
pub fn is_undoable(entries: &[StoredEntry], id: usize) -> bool {
    undoable_record(entries, id).is_ok()
}

pub fn plan(journal: &ChangeJournal, id: usize) -> AppResult<UndoPlan> {
    let entries = journal.read_all()?;
    match undoable_record(&entries, id)? {
        Target::Startup(original) => {
            let reversal = reversal_of(original)?;
            Ok(UndoPlan::Startup {
                entry_id: id,
                item_name: original.display_name(),
                enabled_after: reversal.enabled_after(),
                registry_path: original.registry_path.clone(),
                value_name: original.value_name.clone(),
                current_value_hex: reversal.before_hex.clone(),
                restore_value_hex: reversal.after_hex.clone(),
            })
        }
        Target::App(record) => {
            let plan = plan_app_restore(record)?;
            Ok(UndoPlan::AppRestore {
                entry_id: id,
                display_name: plan.display_name,
                publisher: plan.publisher,
                version: plan.version,
                files_present: plan.files_present,
                from_store: plan.from_store,
            })
        }
        Target::Service(record) => {
            let plan = plan_service_restore(record)?;
            Ok(UndoPlan::Service {
                entry_id: id,
                display_name: plan.display_name,
                name: record.name.clone(),
                current: plan.current,
                restore: plan.restore,
            })
        }
        Target::Debloat(record) => {
            let plan = plan_debloat_restore(record)?;
            Ok(UndoPlan::Debloat {
                entry_id: id,
                name: plan.name,
                group: plan.group,
                location: plan.location,
                reversibility: plan.reversibility,
                values: plan.values,
            })
        }
        Target::Performance(record) => {
            let plan = plan_performance_restore(record)?;
            Ok(UndoPlan::Performance {
                entry_id: id,
                setting: plan.setting,
                current: plan.before,
                restore: plan.after,
            })
        }
    }
}

/// Geri almayı uygular: Önce kayda yazılır (asıl kayda bağlanarak), sonra sistem değiştirilir.
pub fn apply(journal: &ChangeJournal, id: usize) -> AppResult<()> {
    let entries = journal.read_all()?;
    match undoable_record(&entries, id)? {
        Target::Startup(original) => {
            let reversal = reversal_of(original)?;
            let restore = parse_hex(reversal.after_hex.as_deref())?;
            journal.record_undo(id, JournalChange::StartupSetEnabled(reversal.clone()))?;
            restore_approval(reversal.location, &reversal.value_name, restore.as_deref())
        }
        Target::App(record) => restore_app(journal, id, record),
        Target::Service(record) => restore_service(journal, id, record),
        Target::Debloat(record) => restore_debloat(journal, id, record),
        Target::Performance(record) => restore_performance(journal, id, record),
    }
}

/// Store sayfasını açmak için: Kayıt bir uygulama kaldırmasıysa onun aile adı. Arayüz
/// sadece kayıt kimliği gönderir; açılacak adres her zaman kayıt dosyasından gelir.
pub fn removed_app_family(journal: &ChangeJournal, id: usize) -> AppResult<String> {
    let entries = journal.read_all()?;
    match &find(&entries, id).ok_or(AppError::NotFound)?.change {
        JournalChange::AppRemoved(record) => Ok(record.family_name.clone()),
        _ => Err(AppError::NotFound),
    }
}

/// Geri alma kaydını hazırlar: önce = şu anki değer, sonra = asıl değişiklikten önceki değer.
/// Şu anki değer, asıl değişikliğin yazdığından farklıysa çakışma vardır.
fn reversal_of(original: &StartupChangeRecord) -> AppResult<StartupChangeRecord> {
    let written = parse_hex(original.after_hex.as_deref())?;
    let current = read_approval(original.location, &original.value_name);
    if current != written {
        return Err(AppError::UndoConflict);
    }

    Ok(StartupChangeRecord {
        location: original.location,
        registry_path: original.registry_path.clone(),
        value_name: original.value_name.clone(),
        before_hex: current.as_deref().map(approval_hex),
        after_hex: original.before_hex.clone(),
    })
}

fn parse_hex(hex: Option<&str>) -> AppResult<Option<Vec<u8>>> {
    hex.map(|text| approval_bytes(text).ok_or(AppError::NotUndoable))
        .transpose()
}

fn undoable_record(entries: &[StoredEntry], id: usize) -> AppResult<Target<'_>> {
    let entry = find(entries, id).ok_or(AppError::NotFound)?;
    let target = match &entry.change {
        JournalChange::StartupSetEnabled(record) => Target::Startup(record),
        JournalChange::AppRemoved(record) => Target::App(record),
        JournalChange::ServiceStartTypeChanged(record) => Target::Service(record),
        JournalChange::DebloatChanged(record) => Target::Debloat(record),
        JournalChange::PerformanceChanged(record) => Target::Performance(record),
        _ => return Err(AppError::NotUndoable),
    };
    if entry.undo_of.is_some() {
        return Err(AppError::NotUndoable);
    }
    if is_undone(entries, id) {
        return Err(AppError::AlreadyUndone);
    }
    if !was_applied(entries, id) {
        return Err(AppError::NotUndoable);
    }

    let superseded = match target {
        Target::Startup(record) => is_superseded(entries, id, |change| {
            matches!(change, JournalChange::StartupSetEnabled(other)
                if other.location == record.location && other.value_name == record.value_name)
        }),
        Target::App(record) => {
            let never_removed = entries
                .iter()
                .filter(|stored| stored.id > id)
                .filter_map(|stored| stored.entry.as_ref())
                .any(|later| {
                    matches!(&later.change, JournalChange::AppRemovalFailed(failed)
                        if failed.full_name == record.full_name)
                });
            if never_removed {
                return Err(AppError::NotUndoable);
            }
            is_superseded(entries, id, |change| {
                matches!(change, JournalChange::AppRemoved(other)
                    if other.family_name == record.family_name)
            })
        }
        Target::Service(record) => is_superseded(entries, id, |change| {
            matches!(change, JournalChange::ServiceStartTypeChanged(other)
                if other.name.eq_ignore_ascii_case(&record.name))
        }),
        Target::Debloat(record) => is_superseded(
            entries,
            id,
            |change| matches!(change, JournalChange::DebloatChanged(other) if other.id == record.id),
        ),
        Target::Performance(record) => is_superseded(entries, id, |change| {
            matches!(change, JournalChange::PerformanceChanged(other)
                if other.setting == record.setting)
        }),
    };
    if superseded {
        return Err(AppError::Superseded);
    }
    Ok(target)
}

/// Aynı şeyi değiştiren (`same_target`), daha yeni ve hâlâ geçerli bir kayıt var mı? Geri
/// alınmış ya da gerçekleşmemiş kayıtlar ve geri alma kayıtları "geçerli" sayılmaz: Böylece
/// en son değişiklik geri alınınca bir öncekini geri almak mümkün olur.
fn is_superseded(
    entries: &[StoredEntry],
    id: usize,
    same_target: impl Fn(&JournalChange) -> bool,
) -> bool {
    entries
        .iter()
        .filter(|stored| stored.id > id)
        .filter_map(|stored| Some((stored.id, stored.entry.as_ref()?)))
        .any(|(later_id, later)| {
            later.undo_of.is_none()
                && same_target(&later.change)
                && !is_undone(entries, later_id)
                && was_applied(entries, later_id)
        })
}

fn find(entries: &[StoredEntry], id: usize) -> Option<&JournalEntry> {
    entries
        .iter()
        .find(|stored| stored.id == id)
        .and_then(|stored| stored.entry.as_ref())
}

/// Değişiklik gerçekten yapıldı mı? Yapılamadıysa (UAC reddi, hata) sonrasında onu kimliğiyle
/// gösteren bir "gerçekleşmedi" kaydı vardır.
pub fn was_applied(entries: &[StoredEntry], id: usize) -> bool {
    !entries
        .iter()
        .filter_map(|stored| stored.entry.as_ref())
        .any(|entry| {
            let failed_id = match &entry.change {
                JournalChange::ServiceChangeFailed(failed) => failed.change_id,
                JournalChange::DebloatChangeFailed(failed) => failed.change_id,
                JournalChange::PerformanceChangeFailed(failed) => failed.change_id,
                _ => return false,
            };
            failed_id == id
        })
}

/// Kaydı geri alan ve kendisi de geri alınmamış (örn. başarısız olmamış) bir kayıt var mı?
/// Geri alma kayıtları her zaman daha sonra yazıldığı için sadece sonraki kayıtlara bakılır;
/// bu, bozuk bir dosyada sonsuz döngüyü de önler.
pub fn is_undone(entries: &[StoredEntry], id: usize) -> bool {
    entries
        .iter()
        .filter(|stored| stored.id > id)
        .filter_map(|stored| Some((stored.id, stored.entry.as_ref()?)))
        .any(|(later_id, entry)| entry.undo_of == Some(id) && !is_undone(entries, later_id))
}

#[cfg(test)]
mod tests {
    use super::undoable_record;
    use crate::apps::{
        AppRemovalFailedRecord, AppRemovedRecord, AppRestoreFailedRecord, AppRestoredRecord,
        RemovalOutcome,
    };
    use crate::debloat::{
        DebloatChangeFailedRecord, DebloatChangeRecord, DebloatGroup, DebloatOutcome, SwitchState,
    };
    use crate::error::AppError;
    use crate::journal::{JournalChange, JournalEntry, StoredEntry};
    use crate::services::{
        ServiceChangeFailedRecord, ServiceChangeOutcome, ServiceStartTypeRecord, StartType,
    };
    use crate::startup::{StartupChangeRecord, StartupLocation};

    fn toggle(id: usize, name: &str, undo_of: Option<usize>) -> StoredEntry {
        StoredEntry {
            id,
            entry: Some(JournalEntry {
                timestamp_ms: id as u64,
                change: JournalChange::StartupSetEnabled(StartupChangeRecord {
                    location: StartupLocation::UserRegistry,
                    registry_path: String::new(),
                    value_name: name.into(),
                    before_hex: None,
                    after_hex: None,
                }),
                undo_of,
            }),
        }
    }

    fn reason(entries: &[StoredEntry], id: usize) -> Option<AppError> {
        undoable_record(entries, id).err()
    }

    #[test]
    fn latest_change_is_undoable() {
        let entries = [toggle(0, "A", None)];
        assert!(reason(&entries, 0).is_none());
    }

    #[test]
    fn older_change_on_same_value_is_superseded() {
        let entries = [
            toggle(0, "A", None),
            toggle(1, "A", None),
            toggle(2, "B", None),
        ];
        assert!(matches!(reason(&entries, 0), Some(AppError::Superseded)));
        assert!(reason(&entries, 1).is_none());
    }

    #[test]
    fn undone_changes_and_undo_records_are_locked() {
        let entries = [toggle(0, "A", None), toggle(1, "A", Some(0))];
        assert!(matches!(reason(&entries, 0), Some(AppError::AlreadyUndone)));
        assert!(matches!(reason(&entries, 1), Some(AppError::NotUndoable)));
    }

    #[test]
    fn undoing_the_latest_frees_the_previous_one() {
        // 0: A kapatıldı, 1: A açıldı, 2: 1 geri alındı -> 0 artık geri alınabilir.
        let entries = [
            toggle(0, "A", None),
            toggle(1, "A", None),
            toggle(2, "A", Some(1)),
        ];
        assert!(reason(&entries, 0).is_none());
    }

    fn stored(id: usize, change: JournalChange, undo_of: Option<usize>) -> StoredEntry {
        StoredEntry {
            id,
            entry: Some(JournalEntry {
                timestamp_ms: id as u64,
                change,
                undo_of,
            }),
        }
    }

    fn removed(id: usize, name: &str) -> StoredEntry {
        stored(
            id,
            JournalChange::AppRemoved(AppRemovedRecord {
                family_name: format!("{name}_x"),
                full_name: format!("{name}_1_x64__x"),
                name: name.into(),
                display_name: name.into(),
                publisher: String::new(),
                version: "1".into(),
                install_location: None,
                from_store: true,
            }),
            None,
        )
    }

    fn removal_failed(id: usize, name: &str) -> StoredEntry {
        stored(
            id,
            JournalChange::AppRemovalFailed(AppRemovalFailedRecord {
                family_name: format!("{name}_x"),
                full_name: format!("{name}_1_x64__x"),
                display_name: name.into(),
                outcome: RemovalOutcome::InUse,
                message: None,
            }),
            None,
        )
    }

    fn restored(id: usize, name: &str, undo_of: usize) -> StoredEntry {
        stored(
            id,
            JournalChange::AppRestored(AppRestoredRecord {
                family_name: format!("{name}_x"),
                display_name: name.into(),
            }),
            Some(undo_of),
        )
    }

    fn restore_failed(id: usize, name: &str, undo_of: usize) -> StoredEntry {
        stored(
            id,
            JournalChange::AppRestoreFailed(AppRestoreFailedRecord {
                family_name: format!("{name}_x"),
                display_name: name.into(),
                message: "dosyalar yok".into(),
            }),
            Some(undo_of),
        )
    }

    #[test]
    fn removed_app_is_undoable_once() {
        let entries = [removed(0, "A"), removed(1, "B")];
        assert!(reason(&entries, 0).is_none());
        assert!(reason(&entries, 1).is_none());

        let entries = [removed(0, "A"), restored(1, "A", 0)];
        assert!(matches!(reason(&entries, 0), Some(AppError::AlreadyUndone)));
        assert!(matches!(reason(&entries, 1), Some(AppError::NotUndoable)));
    }

    #[test]
    fn failed_removal_is_not_undoable() {
        let entries = [removed(0, "A"), removal_failed(1, "A"), removed(2, "B")];
        assert!(matches!(reason(&entries, 0), Some(AppError::NotUndoable)));
        assert!(reason(&entries, 2).is_none());
    }

    #[test]
    fn failed_restore_makes_the_removal_undoable_again() {
        let entries = [
            removed(0, "A"),
            restored(1, "A", 0),
            restore_failed(2, "A", 1),
        ];
        assert!(reason(&entries, 0).is_none());
        assert!(matches!(reason(&entries, 2), Some(AppError::NotUndoable)));
    }

    #[test]
    fn newer_removal_of_same_app_supersedes_older() {
        // 0: A kaldırıldı, 1: geri getirildi, 2: yeniden kaldırıldı.
        let entries = [removed(0, "A"), restored(1, "A", 0), removed(2, "A")];
        assert!(matches!(reason(&entries, 0), Some(AppError::AlreadyUndone)));
        assert!(reason(&entries, 2).is_none());

        // Geri alınmamış eski bir kayıt (örn. Store'dan elle kurulup yeniden kaldırılmış).
        let entries = [removed(0, "A"), removed(1, "A")];
        assert!(matches!(reason(&entries, 0), Some(AppError::Superseded)));
    }

    #[test]
    fn cleanup_and_unreadable_entries_are_not_undoable() {
        let entries = [
            StoredEntry {
                id: 0,
                entry: Some(JournalEntry {
                    timestamp_ms: 0,
                    change: JournalChange::Unknown,
                    undo_of: None,
                }),
            },
            StoredEntry { id: 1, entry: None },
        ];
        assert!(matches!(reason(&entries, 0), Some(AppError::NotUndoable)));
        assert!(matches!(reason(&entries, 1), Some(AppError::NotFound)));
        assert!(matches!(reason(&entries, 9), Some(AppError::NotFound)));
    }

    fn service(id: usize, name: &str, undo_of: Option<usize>) -> StoredEntry {
        stored(
            id,
            JournalChange::ServiceStartTypeChanged(ServiceStartTypeRecord {
                name: name.into(),
                display_name: name.into(),
                before: StartType::Automatic,
                after: StartType::Manual,
            }),
            undo_of,
        )
    }

    fn service_failed(id: usize, change_id: usize, undo_of: Option<usize>) -> StoredEntry {
        stored(
            id,
            JournalChange::ServiceChangeFailed(ServiceChangeFailedRecord {
                change_id,
                name: "A".into(),
                display_name: "A".into(),
                outcome: ServiceChangeOutcome::Declined,
                message: None,
            }),
            undo_of,
        )
    }

    #[test]
    fn service_change_is_undoable_once_and_in_order() {
        let entries = [service(0, "A", None), service(1, "a", None)];
        assert!(matches!(reason(&entries, 0), Some(AppError::Superseded)));
        assert!(reason(&entries, 1).is_none());

        let entries = [service(0, "A", None), service(1, "A", Some(0))];
        assert!(matches!(reason(&entries, 0), Some(AppError::AlreadyUndone)));
        assert!(matches!(reason(&entries, 1), Some(AppError::NotUndoable)));
    }

    #[test]
    fn service_change_that_never_happened_is_not_undoable() {
        // 1: aynı servis için ikinci deneme, UAC reddedildi -> 0 hâlâ geri alınabilir.
        let entries = [
            service(0, "A", None),
            service(1, "A", None),
            service_failed(2, 1, None),
        ];
        assert!(reason(&entries, 0).is_none());
        assert!(matches!(reason(&entries, 1), Some(AppError::NotUndoable)));
        assert!(matches!(reason(&entries, 2), Some(AppError::NotUndoable)));
    }

    #[test]
    fn declined_service_undo_can_be_tried_again() {
        let entries = [
            service(0, "A", None),
            service(1, "A", Some(0)),
            service_failed(2, 1, Some(1)),
        ];
        assert!(reason(&entries, 0).is_none());
    }

    fn debloat(id: usize, item: &str, undo_of: Option<usize>) -> StoredEntry {
        stored(
            id,
            JournalChange::DebloatChanged(DebloatChangeRecord {
                id: item.into(),
                name: item.into(),
                group: DebloatGroup::Tasks,
                state: SwitchState::Off,
                values: Vec::new(),
            }),
            undo_of,
        )
    }

    fn debloat_failed(id: usize, change_id: usize, undo_of: Option<usize>) -> StoredEntry {
        stored(
            id,
            JournalChange::DebloatChangeFailed(DebloatChangeFailedRecord {
                change_id,
                id: "a".into(),
                name: "a".into(),
                outcome: DebloatOutcome::Failed,
                message: None,
            }),
            undo_of,
        )
    }

    #[test]
    fn debloat_changes_follow_the_same_rules() {
        let entries = [debloat(0, "a", None), debloat(1, "b", None)];
        assert!(reason(&entries, 0).is_none());

        let entries = [debloat(0, "a", None), debloat(1, "a", None)];
        assert!(matches!(reason(&entries, 0), Some(AppError::Superseded)));

        // İkinci deneme gerçekleşmedi: ilki geri alınabilir, ikincisi alınamaz.
        let entries = [
            debloat(0, "a", None),
            debloat(1, "a", None),
            debloat_failed(2, 1, None),
        ];
        assert!(reason(&entries, 0).is_none());
        assert!(matches!(reason(&entries, 1), Some(AppError::NotUndoable)));

        // Başarısız geri alma yeniden denenebilir; başarılısı denenemez.
        let entries = [
            debloat(0, "a", None),
            debloat(1, "a", Some(0)),
            debloat_failed(2, 1, Some(1)),
        ];
        assert!(reason(&entries, 0).is_none());
        assert!(matches!(
            reason(&entries[..2], 0),
            Some(AppError::AlreadyUndone)
        ));
    }

    /// Gerçek kayıt satırlarından: biçim değişirse eski kayıtlar geri alınamaz olurdu.
    fn lines(lines: &[&str]) -> Vec<StoredEntry> {
        lines
            .iter()
            .enumerate()
            .map(|(id, line)| StoredEntry {
                id,
                entry: JournalEntry::parse(line.as_bytes()),
            })
            .collect()
    }

    const TO_BALANCED: &str = r#"{"timestampMs":1,"kind":"performance.changed","change":{"setting":"powerModeOnBattery","before":"bestPerformance","after":"balanced"}}"#;
    const PLUGGED_IN: &str = r#"{"timestampMs":2,"kind":"performance.changed","change":{"setting":"powerModePluggedIn","before":"bestPerformance","after":"balanced"}}"#;
    const UNDO_OF_FIRST: &str = r#"{"timestampMs":3,"kind":"performance.changed","change":{"setting":"powerModeOnBattery","before":"balanced","after":"bestPerformance"},"undoOf":0}"#;
    const UNDO_FAILED: &str = r#"{"timestampMs":4,"kind":"performance.changeFailed","change":{"changeId":1,"setting":"powerModeOnBattery","outcome":"failed","message":null},"undoOf":1}"#;

    #[test]
    fn performance_changes_follow_the_same_rules() {
        // Priz ve pil ayrı ayarlardır, birbirini engellemez.
        let entries = lines(&[TO_BALANCED, PLUGGED_IN]);
        assert!(reason(&entries, 0).is_none());
        assert!(reason(&entries, 1).is_none());

        let entries = lines(&[TO_BALANCED, TO_BALANCED]);
        assert!(matches!(reason(&entries, 0), Some(AppError::Superseded)));

        let entries = lines(&[TO_BALANCED, UNDO_OF_FIRST, UNDO_FAILED]);
        assert!(reason(&entries, 0).is_none());
        assert!(matches!(
            reason(&entries[..2], 0),
            Some(AppError::AlreadyUndone)
        ));
    }
}
