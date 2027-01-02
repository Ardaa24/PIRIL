//! Önerileri kapatma: kuru çalıştırma (plan) ve onaylanan planın uygulanması.
//!
//! Kurallar:
//! - Arayüz yalnızca kimlik gönderir; hangi değerin yazılacağı her zaman katalogdan gelir.
//! - Tüm değişiklikler uygulanmadan ÖNCE kayda yazılır. Biri yazılamazsa hiçbiri yapılmaz.
//! - Başarı, değerler yeniden okunarak anlaşılır.

use std::collections::HashSet;

use super::catalog::{self, Entry};
use super::model::{
    DebloatChangeFailedRecord, DebloatChangeRecord, DebloatOutcome as Outcome, DebloatPlan,
    DebloatResult, PlannedDebloat, SwitchState, Target, ValueChange,
};
use super::suggestions::{self, ValueStore};
use crate::error::AppResult;
use crate::journal::{ChangeJournal, JournalChange};

struct Prepared {
    entry: &'static Entry,
    values: Vec<ValueChange>,
}

/// Hiçbir şeyi değiştirmez; onaylanırsa neyin değişeceğini döndürür.
pub fn plan(store: &impl ValueStore, ids: &[String]) -> DebloatPlan {
    let (prepared, rejected) = prepare(store, ids);
    DebloatPlan {
        items: prepared
            .into_iter()
            .map(|item| PlannedDebloat {
                id: item.entry.id,
                name: item.entry.name,
                registry_path: suggestions::DISPLAY_PATH,
                values: item.values,
            })
            .collect(),
        rejected,
    }
}

/// Seçilen öğeleri kapatır. Bir öğenin başarısızlığı diğerlerini durdurmaz.
pub fn turn_off(
    store: &impl ValueStore,
    ids: &[String],
    journal: &ChangeJournal,
) -> AppResult<Vec<DebloatResult>> {
    let (prepared, mut results) = prepare(store, ids);
    let records: Vec<DebloatChangeRecord> = prepared
        .into_iter()
        .map(|item| DebloatChangeRecord {
            id: item.entry.id.to_owned(),
            name: item.entry.name.to_owned(),
            state: SwitchState::Off,
            values: item.values,
        })
        .collect();

    results.extend(apply(store, records, None, journal)?);
    Ok(results)
}

/// Önce hepsini kayda yazar, sonra değerleri değiştirir. `undo_of` doluysa bu, o kaydın
/// geri alınmasıdır.
pub fn apply(
    store: &impl ValueStore,
    records: Vec<DebloatChangeRecord>,
    undo_of: Option<usize>,
    journal: &ChangeJournal,
) -> AppResult<Vec<DebloatResult>> {
    let log = Log { journal, undo_of };
    let recorded = log.record_all(records)?;

    Ok(recorded
        .into_iter()
        .map(
            |(change_id, record)| match suggestions::write(store, &record.values) {
                Ok(()) => result(&record.id, &record.name, Outcome::Changed, None),
                // Değerler yarım kalmış olabilir: kayıt geri alınabilir kalsın. Geri almada
                // ise tersi: deneme "olmadı" sayılır ki asıl kayıt yeniden denenebilsin.
                Err(error) if !error.rolled_back && undo_of.is_none() => result(
                    &record.id,
                    &record.name,
                    Outcome::Unverified,
                    Some(error.message),
                ),
                Err(error) => {
                    let outcome = if error.rolled_back {
                        Outcome::Failed
                    } else {
                        Outcome::Unverified
                    };
                    log.fail(change_id, &record, outcome, Some(error.message))
                }
            },
        )
        .collect())
}

/// İstenen kimlikleri katalogla ve güncel değerlerle eşleştirir.
fn prepare(store: &impl ValueStore, ids: &[String]) -> (Vec<Prepared>, Vec<DebloatResult>) {
    let mut prepared = Vec::new();
    let mut rejected = Vec::new();
    let mut seen = HashSet::new();

    for id in ids.iter().filter(|id| seen.insert(id.as_str())) {
        let Some(entry) = catalog::find(id) else {
            rejected.push(result(id, id, Outcome::NotFound, None));
            continue;
        };
        let Target::Suggestions(names) = entry.target else {
            rejected.push(result(id, entry.name, Outcome::NotFound, None));
            continue;
        };
        match suggestions::turn_off_changes(store, names) {
            Ok(values) if values.is_empty() => {
                rejected.push(result(id, entry.name, Outcome::AlreadyOff, None));
            }
            Ok(values) => prepared.push(Prepared { entry, values }),
            Err(error) => {
                rejected.push(result(
                    id,
                    entry.name,
                    Outcome::Failed,
                    Some(error.message()),
                ));
            }
        }
    }
    (prepared, rejected)
}

/// Kayıt yazımı. Geri almada kayıtlar `undoOf` ile asıl değişikliğe bağlanır.
struct Log<'a> {
    journal: &'a ChangeJournal,
    undo_of: Option<usize>,
}

impl Log<'_> {
    /// Biri yazılamazsa öncekiler "gerçekleşmedi" diye işaretlenir ve hata döner.
    fn record_all(
        &self,
        records: Vec<DebloatChangeRecord>,
    ) -> AppResult<Vec<(usize, DebloatChangeRecord)>> {
        let mut recorded = Vec::with_capacity(records.len());
        for record in records {
            let change = JournalChange::DebloatChanged(record.clone());
            let written = match self.undo_of {
                Some(original) => self.journal.record_undo(original, change),
                None => self.journal.record(change),
            };
            match written {
                Ok(id) => recorded.push((id, record)),
                Err(error) => {
                    for (id, earlier) in &recorded {
                        self.fail(*id, earlier, Outcome::Failed, Some(error.to_string()));
                    }
                    return Err(error);
                }
            }
        }
        Ok(recorded)
    }

    /// Değişikliğin gerçekleşmediğini yazar. Yazılamazsa sonuç yine de kullanıcıya döner.
    fn fail(
        &self,
        change_id: usize,
        record: &DebloatChangeRecord,
        outcome: Outcome,
        message: Option<String>,
    ) -> DebloatResult {
        let failed = JournalChange::DebloatChangeFailed(DebloatChangeFailedRecord {
            change_id,
            id: record.id.clone(),
            name: record.name.clone(),
            outcome,
            message: message.clone(),
        });
        // Başarısız geri alma kendi denemesine bağlanır: deneme iptal sayılır ve asıl kayıt
        // yeniden geri alınabilir.
        let _ = match self.undo_of {
            Some(_) => self.journal.record_undo(change_id, failed),
            None => self.journal.record(failed),
        };
        result(&record.id, &record.name, outcome, message)
    }
}

fn result(id: &str, name: &str, outcome: Outcome, message: Option<String>) -> DebloatResult {
    DebloatResult {
        id: id.to_owned(),
        name: name.to_owned(),
        outcome,
        message,
    }
}

#[cfg(test)]
mod tests {
    use super::super::suggestions::testing::FakeStore;
    use super::*;
    use crate::journal::testing::TempJournal;

    const TIPS: &str = "SubscribedContent-338389Enabled";
    const START: &str = "SubscribedContent-338388Enabled";
    const PANE: &str = "SystemPaneSuggestionsEnabled";

    fn ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| (*id).to_owned()).collect()
    }

    fn changes(journal: &ChangeJournal) -> Vec<JournalChange> {
        journal
            .read_all()
            .unwrap()
            .into_iter()
            .map(|stored| stored.entry.unwrap().change)
            .collect()
    }

    fn outcomes(results: &[DebloatResult]) -> Vec<(&str, Outcome)> {
        results
            .iter()
            .map(|result| (result.id.as_str(), result.outcome))
            .collect()
    }

    #[test]
    fn plan_changes_nothing_and_explains_rejections() {
        let store = FakeStore::with(&[(TIPS, 0), (PANE, 1)]);
        let plan = plan(
            &store,
            &ids(&[
                "start-suggestions",
                "start-suggestions",
                "windows-tips",
                "ceip-consolidator",
                "yok",
            ]),
        );
        assert_eq!(plan.items.len(), 1);
        assert_eq!(plan.items[0].values.len(), 2);
        assert_eq!(
            outcomes(&plan.rejected),
            [
                ("windows-tips", Outcome::AlreadyOff),
                ("ceip-consolidator", Outcome::NotFound),
                ("yok", Outcome::NotFound),
            ]
        );
        assert_eq!(store.get(PANE).unwrap(), Some(1));
        assert_eq!(store.get(START).unwrap(), None);
    }

    #[test]
    fn turning_off_records_the_previous_values() {
        let (_dir, journal) = TempJournal::new("debloat-off");
        let store = FakeStore::with(&[(PANE, 1)]);
        let results = turn_off(&store, &ids(&["start-suggestions"]), &journal).unwrap();

        assert_eq!(
            outcomes(&results),
            [("start-suggestions", Outcome::Changed)]
        );
        assert_eq!(store.get(START).unwrap(), Some(0));
        assert_eq!(store.get(PANE).unwrap(), Some(0));
        let [JournalChange::DebloatChanged(record)] = &changes(&journal)[..] else {
            panic!("tek bir değişiklik kaydı olmalı");
        };
        let before: Vec<_> = record
            .values
            .iter()
            .map(|value| (value.name.as_str(), value.before))
            .collect();
        assert_eq!(before, [(START, None), (PANE, Some(1))]);
    }

    #[test]
    fn a_refused_write_is_recorded_and_does_not_stop_the_others() {
        let (_dir, journal) = TempJournal::new("debloat-failed");
        let store = FakeStore::with(&[(START, 0), (PANE, 1), (TIPS, 1)]);
        store.fails_on.borrow_mut().push(PANE);
        let results = turn_off(
            &store,
            &ids(&["start-suggestions", "windows-tips"]),
            &journal,
        )
        .unwrap();

        assert_eq!(
            outcomes(&results),
            [
                ("start-suggestions", Outcome::Failed),
                ("windows-tips", Outcome::Changed),
            ]
        );
        // İki değişiklik ve ilkinin gerçekleşmediğini söyleyen kayıt.
        assert_eq!(changes(&journal).len(), 3);
    }

    #[test]
    fn a_half_finished_change_stays_undoable() {
        let (_dir, journal) = TempJournal::new("debloat-half");
        let store = FakeStore::with(&[(START, 1), (PANE, 1)]);
        // START yazılır ama geri döndürülemez; PANE hiç yazılamaz.
        store.locks_after_write.set(Some(START));
        store.fails_on.borrow_mut().push(PANE);
        let results = turn_off(&store, &ids(&["start-suggestions"]), &journal).unwrap();

        assert_eq!(results[0].outcome, Outcome::Unverified);
        assert_eq!(store.get(START).unwrap(), Some(0));
        assert!(matches!(
            &changes(&journal)[..],
            [JournalChange::DebloatChanged(_)]
        ));
    }

    #[test]
    fn a_rolled_back_change_is_marked_as_not_applied() {
        let (_dir, journal) = TempJournal::new("debloat-ignored");
        let store = FakeStore::with(&[(TIPS, 1)]);
        store.ignores_writes.set(true);
        let results = turn_off(&store, &ids(&["windows-tips"]), &journal).unwrap();

        assert_eq!(results[0].outcome, Outcome::Failed);
        assert!(matches!(
            &changes(&journal)[..],
            [
                JournalChange::DebloatChanged(_),
                JournalChange::DebloatChangeFailed(failed),
            ] if failed.change_id == 0
        ));
    }

    #[test]
    fn nothing_changes_when_the_journal_cannot_be_written() {
        let (dir, journal) = TempJournal::new("debloat-unwritable");
        std::fs::create_dir_all(dir.file()).unwrap();
        let store = FakeStore::with(&[(TIPS, 1)]);
        assert!(turn_off(&store, &ids(&["windows-tips"]), &journal).is_err());
        assert_eq!(store.get(TIPS).unwrap(), Some(1));
    }

    /// Gerçek ayarları SADECE OKUR: kuru çalıştırma planını yazdırır, hiçbir şeyi değiştirmez.
    /// Elle çalıştırılır: `cargo test plans_debloat_on_this_machine -- --ignored --nocapture`
    #[test]
    #[ignore = "gerçek sistem verisi okur"]
    fn plans_debloat_on_this_machine() {
        let all = ids(&["settings-suggestions", "start-suggestions", "windows-tips"]);
        println!("{:#?}", plan(&suggestions::open_for_read().unwrap(), &all));
    }
}
