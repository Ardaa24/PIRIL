//! Geri Al: Kayıttaki bir başlangıç değişikliğini önceki değerine döndürür.
//!
//! Kurallar (sıra önemli, ilk uyan neden gösterilir):
//! 1. Sadece başlangıç aç/kapat kayıtları geri alınır; temizlik geri alınamaz.
//! 2. Geri alma kaydının kendisi geri alınmaz (yığın gibi: son yapılan önce geri alınır).
//! 3. Zaten geri alınmış kayıt tekrar geri alınmaz.
//! 4. Aynı ayarda daha yeni ve hâlâ geçerli bir değişiklik varsa önce o geri alınmalıdır.
//! 5. Kayıt defterindeki güncel değer, değişikliğin yazdığıyla aynı olmalıdır; değilse
//!    başkası değiştirmiştir ve geri almak onu ezerdi (çakışma).

use serde::Serialize;

use crate::error::{AppError, AppResult};
use crate::journal::{ChangeJournal, JournalChange, JournalEntry, StoredEntry};
use crate::startup::{
    StartupChangeRecord, approval_bytes, approval_hex, read_approval, restore_approval,
};

/// Kuru çalıştırma sonucu: Geri alınırsa kayıt defterine tam olarak ne yazılacağı.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UndoPlan {
    pub entry_id: usize,
    pub item_name: String,
    /// Geri alındıktan sonra öğe açılışta başlayacak mı?
    pub enabled_after: bool,
    pub registry_path: String,
    pub value_name: String,
    pub current_value_hex: Option<String>,
    /// `None`: değer silinecek (Windows bunu "açık" sayar).
    pub restore_value_hex: Option<String>,
}

/// Bir kaydın, kayıt defterine bakmadan, kurallara göre geri alınabilir olup olmadığı.
pub fn is_undoable(entries: &[StoredEntry], id: usize) -> bool {
    undoable_record(entries, id).is_ok()
}

pub fn plan(journal: &ChangeJournal, id: usize) -> AppResult<UndoPlan> {
    let entries = journal.read_all()?;
    let original = undoable_record(&entries, id)?;
    let reversal = reversal_of(original)?;

    Ok(UndoPlan {
        entry_id: id,
        item_name: original.display_name(),
        enabled_after: reversal.enabled_after(),
        registry_path: original.registry_path.clone(),
        value_name: original.value_name.clone(),
        current_value_hex: reversal.before_hex.clone(),
        restore_value_hex: reversal.after_hex.clone(),
    })
}

/// Geri almayı uygular: Önce kayda yazılır (asıl kayda bağlanarak), sonra değer döndürülür.
pub fn apply(journal: &ChangeJournal, id: usize) -> AppResult<()> {
    let entries = journal.read_all()?;
    let original = undoable_record(&entries, id)?;
    let reversal = reversal_of(original)?;
    let restore = parse_hex(reversal.after_hex.as_deref())?;

    journal.record_undo(id, JournalChange::StartupSetEnabled(reversal.clone()))?;
    restore_approval(reversal.location, &reversal.value_name, restore.as_deref())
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

fn undoable_record(entries: &[StoredEntry], id: usize) -> AppResult<&StartupChangeRecord> {
    let entry = find(entries, id).ok_or(AppError::NotFound)?;
    let JournalChange::StartupSetEnabled(record) = &entry.change else {
        return Err(AppError::NotUndoable);
    };
    if entry.undo_of.is_some() {
        return Err(AppError::NotUndoable);
    }
    if is_undone(entries, id) {
        return Err(AppError::AlreadyUndone);
    }

    // Sonraki kayıtlardan geri alınmış olanlar ve geri alma kayıtları "geçerli" sayılmaz:
    // Böylece en son değişiklik geri alınınca bir öncekini geri almak mümkün olur.
    let superseded = entries
        .iter()
        .filter(|stored| stored.id > id && !is_undone(entries, stored.id))
        .filter_map(|stored| stored.entry.as_ref())
        .filter(|later| later.undo_of.is_none())
        .any(|later| {
            matches!(&later.change, JournalChange::StartupSetEnabled(other)
                if other.location == record.location && other.value_name == record.value_name)
        });
    if superseded {
        return Err(AppError::Superseded);
    }
    Ok(record)
}

fn find(entries: &[StoredEntry], id: usize) -> Option<&JournalEntry> {
    entries
        .iter()
        .find(|stored| stored.id == id)
        .and_then(|stored| stored.entry.as_ref())
}

fn is_undone(entries: &[StoredEntry], id: usize) -> bool {
    entries
        .iter()
        .filter_map(|stored| stored.entry.as_ref())
        .any(|entry| entry.undo_of == Some(id))
}

#[cfg(test)]
mod tests {
    use super::undoable_record;
    use crate::error::AppError;
    use crate::journal::{JournalChange, JournalEntry, StoredEntry};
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
}
