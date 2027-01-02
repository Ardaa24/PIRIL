use super::model::{HistoryEntry, HistoryEvent};
use super::undo;
use crate::error::AppResult;
use crate::journal::{ChangeJournal, JournalChange, StoredEntry};

/// Tüm kayıtları en yenisi üstte olacak şekilde, geri alma bağlantılarıyla döndürür.
pub fn list(journal: &ChangeJournal) -> AppResult<Vec<HistoryEntry>> {
    Ok(build(journal.read_all()?))
}

fn build(stored: Vec<StoredEntry>) -> Vec<HistoryEntry> {
    let flags: Vec<(bool, bool)> = stored
        .iter()
        .map(|entry| {
            (
                undo::is_undoable(&stored, entry.id),
                !undo::was_applied(&stored, entry.id),
            )
        })
        .collect();
    // Başarısız olan (kendisi de geri alınmış sayılan) bir geri alma denemesi, asıl kaydı
    // "geri alındı" göstermez.
    let links: Vec<(usize, usize)> = stored
        .iter()
        .filter_map(|stored| Some((stored.entry.as_ref()?.undo_of?, stored.id)))
        .filter(|(_, by)| !undo::is_undone(&stored, *by))
        .collect();
    let mut entries: Vec<HistoryEntry> = stored
        .into_iter()
        .zip(flags)
        .map(|(entry, (undoable, not_applied))| HistoryEntry {
            undoable,
            not_applied,
            ..to_history(entry)
        })
        .collect();

    for (undone, by) in links {
        if let Some(target) = entries.iter_mut().find(|entry| entry.id == undone) {
            target.undone_by = Some(by);
        }
    }

    entries.reverse();
    entries
}

fn to_history(stored: StoredEntry) -> HistoryEntry {
    let Some(entry) = stored.entry else {
        return HistoryEntry {
            id: stored.id,
            timestamp_ms: None,
            event: HistoryEvent::Unreadable,
            undo_of: None,
            undone_by: None,
            undoable: false,
            not_applied: false,
        };
    };

    HistoryEntry {
        id: stored.id,
        timestamp_ms: Some(entry.timestamp_ms),
        event: to_event(&entry.change),
        undo_of: entry.undo_of,
        undone_by: None,
        undoable: false,
        not_applied: false,
    }
}

fn to_event(change: &JournalChange) -> HistoryEvent {
    match change {
        JournalChange::StartupSetEnabled(record) => HistoryEvent::StartupToggled {
            name: record.display_name(),
            location: record.location,
            enabled: record.enabled_after(),
        },
        JournalChange::CleanupStarted(record) => HistoryEvent::CleanupStarted {
            targets: record.targets.clone(),
        },
        JournalChange::CleanupFinished(record) => HistoryEvent::CleanupFinished {
            target: record.target,
            deleted_files: record.outcome.deleted_files,
            freed_bytes: record.outcome.freed_bytes,
            skipped_files: record.outcome.skipped_files,
        },
        JournalChange::RestorePointCreated(record) => HistoryEvent::RestorePointCreated {
            description: record.description.clone(),
        },
        JournalChange::AppRemoved(record) => HistoryEvent::AppRemoved {
            display_name: record.display_name.clone(),
            publisher: record.publisher.clone(),
            version: record.version.clone(),
        },
        JournalChange::AppRemovalFailed(record) => HistoryEvent::AppRemovalFailed {
            display_name: record.display_name.clone(),
            outcome: record.outcome,
            message: record.message.clone(),
        },
        JournalChange::AppRestored(record) => HistoryEvent::AppRestored {
            display_name: record.display_name.clone(),
        },
        JournalChange::AppRestoreFailed(record) => HistoryEvent::AppRestoreFailed {
            display_name: record.display_name.clone(),
            message: record.message.clone(),
        },
        JournalChange::ServiceStartTypeChanged(record) => HistoryEvent::ServiceStartTypeChanged {
            display_name: record.display_name.clone(),
            before: record.before,
            after: record.after,
        },
        JournalChange::ServiceChangeFailed(record) => HistoryEvent::ServiceChangeFailed {
            display_name: record.display_name.clone(),
            outcome: record.outcome,
            message: record.message.clone(),
        },
        JournalChange::DebloatChanged(record) => HistoryEvent::DebloatChanged {
            name: record.name.clone(),
            group: record.group,
            state: record.state,
        },
        JournalChange::DebloatChangeFailed(record) => HistoryEvent::DebloatChangeFailed {
            name: record.name.clone(),
            outcome: record.outcome,
            message: record.message.clone(),
        },
        JournalChange::PerformanceChanged(record) => HistoryEvent::PerformanceChanged {
            setting: record.setting,
            before: record.before,
            after: record.after,
        },
        JournalChange::PerformanceChangeFailed(record) => HistoryEvent::PerformanceChangeFailed {
            setting: record.setting,
            outcome: record.outcome,
            message: record.message.clone(),
        },
        JournalChange::Unknown => HistoryEvent::Unknown,
    }
}

#[cfg(test)]
mod machine_tests {
    /// Bu makinedeki gerçek değişiklik kaydını SADECE OKUR.
    /// Elle çalıştırılır: `cargo test reads_this_machines_journal -- --ignored --nocapture`
    #[test]
    #[ignore = "gerçek kayıt dosyasını okur"]
    fn reads_this_machines_journal() {
        let path = std::path::PathBuf::from(std::env::var_os("APPDATA").unwrap())
            .join(r"com.piril.app\changes.jsonl");
        let journal = crate::journal::ChangeJournal::new(path);
        for entry in super::list(&journal).unwrap() {
            println!(
                "#{:<3} geri_alinabilir={:<5} geri_alan={:?} {:?}",
                entry.id, entry.undoable, entry.undone_by, entry.event
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::build;
    use crate::history::model::HistoryEvent;
    use crate::journal::{JournalChange, JournalEntry, StoredEntry};
    use crate::services::{
        ServiceChangeFailedRecord, ServiceChangeOutcome, ServiceStartTypeRecord, StartType,
    };
    use crate::startup::{StartupChangeRecord, StartupLocation};

    fn toggle(id: usize, after_hex: &str, undo_of: Option<usize>) -> StoredEntry {
        StoredEntry {
            id,
            entry: Some(JournalEntry {
                timestamp_ms: id as u64,
                change: JournalChange::StartupSetEnabled(StartupChangeRecord {
                    location: StartupLocation::UserFolder,
                    registry_path: String::new(),
                    value_name: "Uygulama.lnk".into(),
                    before_hex: None,
                    after_hex: Some(after_hex.into()),
                }),
                undo_of,
            }),
        }
    }

    #[test]
    fn newest_first_with_undo_links_and_readable_events() {
        let entries = build(vec![
            toggle(0, "03 00 00 00", None),
            StoredEntry { id: 1, entry: None },
            toggle(2, "02 00 00 00", Some(0)),
        ]);

        let ids: Vec<usize> = entries.iter().map(|entry| entry.id).collect();
        assert_eq!(ids, [2, 1, 0]);
        assert_eq!(entries[2].undone_by, Some(2));
        assert!(
            !entries[2].undoable,
            "geri alınmış kayıt tekrar geri alınamaz"
        );
        assert!(
            !entries[0].undoable,
            "geri alma kaydının kendisi geri alınamaz"
        );
        assert_eq!(entries[1].event, HistoryEvent::Unreadable);
        assert_eq!(
            entries[2].event,
            HistoryEvent::StartupToggled {
                name: "Uygulama".into(),
                location: StartupLocation::UserFolder,
                enabled: false,
            }
        );
    }

    #[test]
    fn declined_service_undo_is_marked_and_does_not_hide_the_original() {
        let entry = |id, change, undo_of| StoredEntry {
            id,
            entry: Some(JournalEntry {
                timestamp_ms: 0,
                change,
                undo_of,
            }),
        };
        let changed = || {
            JournalChange::ServiceStartTypeChanged(ServiceStartTypeRecord {
                name: "A".into(),
                display_name: "A".into(),
                before: StartType::Automatic,
                after: StartType::Manual,
            })
        };
        let failed = JournalChange::ServiceChangeFailed(ServiceChangeFailedRecord {
            change_id: 1,
            name: "A".into(),
            display_name: "A".into(),
            outcome: ServiceChangeOutcome::Declined,
            message: None,
        });

        // En yenisi üstte: [2: başarısız, 1: geri alma denemesi, 0: asıl değişiklik].
        let entries = build(vec![
            entry(0, changed(), None),
            entry(1, changed(), Some(0)),
            entry(2, failed, Some(1)),
        ]);
        assert!(entries[2].undoable);
        assert_eq!(entries[2].undone_by, None);
        assert!(!entries[2].not_applied);
        assert!(entries[1].not_applied);
    }
}
