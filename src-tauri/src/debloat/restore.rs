//! Kapatılan bir öğeyi geri açma: önerilerde kayıttaki önceki değerlere dönme, diğerlerinde
//! yönetici onayıyla yeniden açma.

use super::catalog::{self, Entry};
use super::change::{self, Change};
use super::edge;
use super::machine::{Machine, ThisMachine};
use super::model::{
    DebloatChangeRecord, DebloatGroup, DebloatOutcome as Outcome, Reading, Reversibility,
    SwitchState, Target, ValueChange,
};
use super::suggestions::ValueStore;
use crate::error::{AppError, AppResult};
use crate::journal::ChangeJournal;

/// Kuru çalıştırma sonucu.
#[derive(Debug, PartialEq, Eq)]
pub struct DebloatRestorePlan {
    pub name: &'static str,
    pub group: DebloatGroup,
    pub location: &'static str,
    pub reversibility: Reversibility,
    /// `before`: şu anki değer, `after`: dönülecek değer. Kayıt defteri ayarlarında dolu.
    pub values: Vec<ValueChange>,
}

/// Hiçbir şeyi değiştirmez; öğe Pırıl'dan sonra değiştirildiyse hata döner.
pub fn plan(record: &DebloatChangeRecord) -> AppResult<DebloatRestorePlan> {
    let change = prepare(&ThisMachine, record)?;
    let target = change.entry.target;
    Ok(DebloatRestorePlan {
        name: change.entry.name,
        group: target.group(),
        location: target.location(),
        reversibility: change.entry.reversibility,
        values: change.values,
    })
}

/// Önce kayda yazılır (`undoOf` ile), sonra öğe geri açılır.
pub fn apply(journal: &ChangeJournal, id: usize, record: &DebloatChangeRecord) -> AppResult<()> {
    apply_with(&ThisMachine, journal, id, record)
}

fn apply_with(
    machine: &impl Machine,
    journal: &ChangeJournal,
    id: usize,
    record: &DebloatChangeRecord,
) -> AppResult<()> {
    let change = prepare(machine, record)?;
    let result = change::apply(machine, vec![change], Some(id), journal)?
        .into_iter()
        .next()
        .ok_or(AppError::NotFound)?;
    match result.outcome {
        Outcome::Changed | Outcome::PendingRestart => Ok(()),
        Outcome::Declined => Err(AppError::ElevationDeclined),
        Outcome::Unverified => Err(AppError::Unverified),
        Outcome::NotFound => Err(AppError::DebloatItemMissing),
        Outcome::AlreadyOff | Outcome::Failed => Err(AppError::System(
            result
                .message
                .unwrap_or_else(|| "öğe yeniden açılamadı".to_owned()),
        )),
    }
}

/// Kaydı katalogla ve güncel durumla doğrular. Kayıt dosyası elle değiştirilmiş olabilir; bu
/// yüzden hedef kayıttan değil katalogdan gelir.
fn prepare(machine: &impl Machine, record: &DebloatChangeRecord) -> AppResult<Change> {
    let entry = catalog::find(&record.id).ok_or(AppError::NotUndoable)?;
    let values = match entry.target {
        Target::Suggestions(names) => reversal(&machine.suggestions(false)?, names, record)?,
        Target::EdgePolicy(name) => {
            require_off(machine, entry)?;
            vec![edge::change_to(name, SwitchState::On)]
        }
        Target::Task(_) | Target::Feature(_) => {
            require_off(machine, entry)?;
            Vec::new()
        }
    };
    Ok(Change {
        entry,
        state: SwitchState::On,
        values,
    })
}

fn require_off(machine: &impl Machine, entry: &Entry) -> AppResult<()> {
    let is_feature = entry.target.group() == DebloatGroup::Features;
    match machine.read(&[entry]).first() {
        Some(Reading::Present(SwitchState::Off)) => Ok(()),
        // Kapatma henüz tamamlanmamış da olabilir, başkası yeniden açmış da; ayırt edilemez.
        Some(Reading::Present(SwitchState::On) | Reading::Unreadable) if is_feature => {
            Err(AppError::FeatureNotOff)
        }
        // Biri Pırıl'dan sonra (örn. bir Windows güncellemesi) zaten açmış.
        Some(Reading::Present(SwitchState::On)) => Err(AppError::UndoConflict),
        Some(Reading::Missing) => Err(AppError::DebloatItemMissing),
        Some(Reading::Unreadable) | None => {
            Err(AppError::System("öğenin durumu okunamadı".to_owned()))
        }
    }
}

/// Yalnızca katalogdaki öğenin kendi değerlerine (`names`) dokunulur. Her değer ya Pırıl'ın yazdığı ya da (değişiklik yarım kaldıysa) önceki hâlinde
/// olmalıdır; başka bir değer, araya giren bir değişiklik demektir.
fn reversal(
    store: &impl ValueStore,
    names: &[&str],
    record: &DebloatChangeRecord,
) -> AppResult<Vec<ValueChange>> {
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
    use super::super::machine::testing::{FakeLaunch, FakeMachine};
    use super::*;
    use crate::elevation::Task;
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

    fn record(id: &str, values: Vec<ValueChange>) -> DebloatChangeRecord {
        DebloatChangeRecord {
            id: id.into(),
            name: id.into(),
            group: DebloatGroup::Suggestions,
            state: SwitchState::Off,
            values,
        }
    }

    fn start_record() -> DebloatChangeRecord {
        record(
            "start-suggestions",
            vec![value(START, None), value(PANE, Some(1))],
        )
    }

    fn with_values(values: &[(&str, u32)]) -> FakeMachine {
        FakeMachine::new(values, &[])
    }

    fn with_task(state: SwitchState) -> FakeMachine {
        FakeMachine::new(&[], &[("autochk-proxy", state)])
    }

    fn links(journal: &ChangeJournal) -> Vec<Option<usize>> {
        let entries = journal.read_all().unwrap();
        entries
            .into_iter()
            .map(|stored| stored.entry.unwrap().undo_of)
            .collect()
    }

    fn error(machine: &FakeMachine, record: &DebloatChangeRecord) -> Option<AppError> {
        prepare(machine, record).err()
    }

    #[test]
    fn previous_values_come_back_and_missing_ones_are_removed() {
        let (_dir, journal) = TempJournal::new("debloat-undo");
        let machine = with_values(&[(START, 0), (PANE, 0)]);
        apply_with(&machine, &journal, 7, &start_record()).unwrap();

        assert_eq!(machine.store.get(START).unwrap(), None);
        assert_eq!(machine.store.get(PANE).unwrap(), Some(1));
        assert_eq!(links(&journal), [Some(7)]);
    }

    #[test]
    fn a_half_finished_change_can_still_be_undone() {
        let machine = with_values(&[(START, 0), (PANE, 1)]);
        let change = prepare(&machine, &start_record()).ok().unwrap();
        assert_eq!(change.values.len(), 1);
        assert_eq!(change.values[0].name, START);
    }

    #[test]
    fn later_changes_by_others_are_a_conflict() {
        for values in [&[(START, 0), (PANE, 5)][..], &[(PANE, 1)][..]] {
            let error = error(&with_values(values), &start_record());
            assert!(matches!(error, Some(AppError::UndoConflict)), "{values:?}");
        }
        // Görevi bir Windows güncellemesi yeniden açmış.
        let error = error(
            &with_task(SwitchState::On),
            &record("autochk-proxy", Vec::new()),
        );
        assert!(matches!(error, Some(AppError::UndoConflict)));
    }

    #[test]
    fn a_tampered_record_cannot_reach_anything_else() {
        let machine = with_values(&[("Baska", 0)]);
        for tampered in [
            record("start-suggestions", vec![value("Baska", Some(1))]),
            record("start-suggestions", Vec::new()),
            record(r"\Microsoft\Windows\Defrag\ScheduledDefrag", Vec::new()),
        ] {
            assert!(
                matches!(error(&machine, &tampered), Some(AppError::NotUndoable)),
                "{}",
                tampered.id
            );
        }
    }

    #[test]
    fn a_failed_undo_is_linked_to_its_own_attempt() {
        let (_dir, journal) = TempJournal::new("debloat-undo-failed");
        let machine = with_values(&[(START, 0), (PANE, 0)]);
        machine.store.ignores_writes.set(true);
        assert!(apply_with(&machine, &journal, 7, &start_record()).is_err());
        assert_eq!(links(&journal), [Some(7), Some(0)]);
    }

    #[test]
    fn a_task_is_turned_on_again_with_admin() {
        let (_dir, journal) = TempJournal::new("debloat-undo-task");
        let machine = with_task(SwitchState::Off);
        apply_with(&machine, &journal, 3, &record("autochk-proxy", Vec::new())).unwrap();
        assert_eq!(
            *machine.launched.borrow(),
            [Task::TurnOnDebloat(vec!["autochk-proxy".into()])]
        );
        assert_eq!(
            machine.state("autochk-proxy"),
            Some(Reading::Present(SwitchState::On))
        );
        assert_eq!(links(&journal), [Some(3)]);
    }

    #[test]
    fn an_edge_policy_is_removed_with_admin_and_ignores_the_recorded_values() {
        let (_dir, journal) = TempJournal::new("debloat-undo-edge");
        let machine = FakeMachine::new(&[], &[("edge-startup-boost", SwitchState::Off)]);
        // Kayıttaki ad değiştirilmiş olsa bile yalnızca katalogdaki değere dokunulur.
        let tampered = record("edge-startup-boost", vec![value("Baska", Some(5))]);
        let change = prepare(&machine, &tampered).ok().unwrap();
        assert_eq!(
            change.values,
            [edge::change_to("StartupBoostEnabled", SwitchState::On)]
        );

        apply_with(&machine, &journal, 3, &tampered).unwrap();
        assert_eq!(
            *machine.launched.borrow(),
            [Task::TurnOnDebloat(vec!["edge-startup-boost".into()])]
        );
        assert_eq!(links(&journal), [Some(3)]);
    }

    #[test]
    fn an_edge_policy_changed_by_someone_else_is_a_conflict() {
        let machine = FakeMachine::new(&[], &[("edge-background-mode", SwitchState::On)]);
        let error = error(&machine, &record("edge-background-mode", Vec::new()));
        assert!(matches!(error, Some(AppError::UndoConflict)));
    }

    #[test]
    fn declining_admin_keeps_the_original_undoable() {
        let (_dir, journal) = TempJournal::new("debloat-undo-declined");
        let machine = with_task(SwitchState::Off).launching(FakeLaunch::Declined);
        let result = apply_with(&machine, &journal, 3, &record("autochk-proxy", Vec::new()));
        assert!(matches!(result, Err(AppError::ElevationDeclined)));
        assert_eq!(links(&journal), [Some(3), Some(0)]);
    }

    #[test]
    fn a_feature_waiting_for_a_restart_is_explained() {
        let machine = FakeMachine::new(&[], &[("work-folders", SwitchState::On)]);
        let error = error(&machine, &record("work-folders", Vec::new()));
        assert!(matches!(error, Some(AppError::FeatureNotOff)));
    }

    #[test]
    fn an_undo_that_needs_a_restart_counts_as_done() {
        let (_dir, journal) = TempJournal::new("debloat-undo-restart");
        let machine = FakeMachine::new(&[], &[("work-folders", SwitchState::Off)])
            .launching(FakeLaunch::NeedsRestart);
        apply_with(&machine, &journal, 3, &record("work-folders", Vec::new())).unwrap();
        assert_eq!(links(&journal), [Some(3)]);
    }
}
