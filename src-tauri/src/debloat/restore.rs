//! Kapatılan bir öneriyi geri açma: kayıttaki önceki değerlere dönme.

use super::catalog;
use super::change;
use super::model::{
    DebloatChangeRecord, DebloatOutcome as Outcome, SwitchState, Target, ValueChange,
};
use super::suggestions::{self, ValueStore};
use crate::error::{AppError, AppResult};
use crate::journal::ChangeJournal;

/// Kuru çalıştırma sonucu.
#[derive(Debug, PartialEq, Eq)]
pub struct DebloatRestorePlan {
    pub name: String,
    pub registry_path: &'static str,
    /// `before`: şu anki değer, `after`: dönülecek değer.
    pub values: Vec<ValueChange>,
}

/// Hiçbir şeyi değiştirmez; değerler Pırıl'dan sonra değiştirildiyse hata döner.
pub fn plan(record: &DebloatChangeRecord) -> AppResult<DebloatRestorePlan> {
    Ok(DebloatRestorePlan {
        name: record.name.clone(),
        registry_path: suggestions::DISPLAY_PATH,
        values: reversal(&suggestions::open_for_read()?, record)?,
    })
}

/// Önce kayda yazılır (`undoOf` ile), sonra değerler döndürülür.
pub fn apply(journal: &ChangeJournal, id: usize, record: &DebloatChangeRecord) -> AppResult<()> {
    apply_with(&suggestions::open_for_write()?, journal, id, record)
}

fn apply_with(
    store: &impl ValueStore,
    journal: &ChangeJournal,
    id: usize,
    record: &DebloatChangeRecord,
) -> AppResult<()> {
    let undo = DebloatChangeRecord {
        state: SwitchState::On,
        values: reversal(store, record)?,
        ..record.clone()
    };
    let result = change::apply(store, vec![undo], Some(id), journal)?
        .into_iter()
        .next()
        .ok_or(AppError::NotFound)?;
    match result.outcome {
        Outcome::Changed => Ok(()),
        Outcome::Unverified => Err(AppError::Unverified),
        _ => Err(AppError::System(
            result
                .message
                .unwrap_or_else(|| "ayar değiştirilemedi".to_owned()),
        )),
    }
}

/// Kayıt dosyası elle değiştirilmiş olabilir: Yalnızca katalogdaki öğenin kendi değerlerine
/// dokunulur. Her değer ya Pırıl'ın yazdığı ya da (değişiklik yarım kaldıysa) önceki hâlinde
/// olmalıdır; başka bir değer, araya giren bir değişiklik demektir.
fn reversal(store: &impl ValueStore, record: &DebloatChangeRecord) -> AppResult<Vec<ValueChange>> {
    let Some(Target::Suggestions(names)) = catalog::find(&record.id).map(|entry| entry.target)
    else {
        return Err(AppError::NotUndoable);
    };
    if record.values.is_empty()
        || !record
            .values
            .iter()
            .all(|value| names.contains(&value.name.as_str()))
    {
        return Err(AppError::NotUndoable);
    }

    let mut changes = Vec::new();
    for value in &record.values {
        let current = store.get(&value.name)?;
        if current == value.before {
            continue;
        }
        if current != value.after {
            return Err(AppError::UndoConflict);
        }
        changes.push(ValueChange {
            name: value.name.clone(),
            before: current,
            after: value.before,
        });
    }
    // Hepsi zaten eski hâlinde: biri Pırıl'dan sonra önerileri yeniden açmış.
    if changes.is_empty() {
        return Err(AppError::UndoConflict);
    }
    Ok(changes)
}

#[cfg(test)]
mod tests {
    use super::super::suggestions::testing::FakeStore;
    use super::*;
    use crate::journal::testing::TempJournal;

    const START: &str = "SubscribedContent-338388Enabled";
    const PANE: &str = "SystemPaneSuggestionsEnabled";

    fn value(name: &str, before: Option<u32>) -> ValueChange {
        ValueChange {
            name: name.into(),
            before,
            after: Some(0),
        }
    }

    fn record(values: Vec<ValueChange>) -> DebloatChangeRecord {
        DebloatChangeRecord {
            id: "start-suggestions".into(),
            name: "Başlat önerileri".into(),
            state: SwitchState::Off,
            values,
        }
    }

    fn start_record() -> DebloatChangeRecord {
        record(vec![value(START, None), value(PANE, Some(1))])
    }

    #[test]
    fn previous_values_come_back_and_missing_ones_are_removed() {
        let (_dir, journal) = TempJournal::new("debloat-undo");
        let store = FakeStore::with(&[(START, 0), (PANE, 0)]);
        apply_with(&store, &journal, 7, &start_record()).unwrap();

        assert_eq!(store.get(START).unwrap(), None);
        assert_eq!(store.get(PANE).unwrap(), Some(1));
        let entries = journal.read_all().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].entry.as_ref().unwrap().undo_of, Some(7));
    }

    #[test]
    fn a_half_finished_change_can_still_be_undone() {
        let store = FakeStore::with(&[(START, 0), (PANE, 1)]);
        let changes = reversal(&store, &start_record()).unwrap();
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].name, START);
    }

    #[test]
    fn later_changes_by_others_are_a_conflict() {
        for values in [&[(START, 0), (PANE, 5)][..], &[(PANE, 1)][..]] {
            let result = reversal(&FakeStore::with(values), &start_record());
            assert!(matches!(result, Err(AppError::UndoConflict)), "{values:?}");
        }
    }

    #[test]
    fn a_tampered_record_cannot_reach_other_values() {
        let store = FakeStore::with(&[("Baska", 0)]);
        let other_value = record(vec![value("Baska", Some(1))]);
        assert!(matches!(
            reversal(&store, &other_value),
            Err(AppError::NotUndoable)
        ));
        let other_id = DebloatChangeRecord {
            id: "yok".into(),
            ..start_record()
        };
        assert!(matches!(
            reversal(&store, &other_id),
            Err(AppError::NotUndoable)
        ));
    }

    #[test]
    fn a_failed_undo_is_linked_to_its_own_attempt() {
        let (_dir, journal) = TempJournal::new("debloat-undo-failed");
        let store = FakeStore::with(&[(START, 0), (PANE, 0)]);
        store.ignores_writes.set(true);
        assert!(apply_with(&store, &journal, 7, &start_record()).is_err());
        let links: Vec<_> = journal
            .read_all()
            .unwrap()
            .into_iter()
            .map(|stored| stored.entry.unwrap().undo_of)
            .collect();
        assert_eq!(links, [Some(7), Some(0)]);
    }
}
