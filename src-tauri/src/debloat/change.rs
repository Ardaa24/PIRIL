//! Öğeleri kapatma: kuru çalıştırma (plan) ve onaylanan planın uygulanması.
//!
//! Kurallar:
//! - Arayüz yalnızca kimlik gönderir; neyin değişeceği her zaman katalogdan gelir.
//! - Tüm değişiklikler uygulanmadan ÖNCE kayda yazılır. Biri yazılamazsa hiçbiri yapılmaz.
//! - Öneriler bu süreçte, yönetici isteyen öğeler tek bir UAC onayıyla değiştirilir.
//! - Sonuç, yönetici kopyasının sözüne göre değil, durum yeniden okunarak belirlenir.

use std::collections::HashSet;
use std::time::Duration;

use super::catalog::{self, Entry};
use super::edge;
use super::exit_code;
use super::machine::Machine;
use super::model::{
    DebloatChangeFailedRecord, DebloatChangeRecord, DebloatGroup, DebloatOutcome as Outcome,
    DebloatPlan, DebloatResult, PlannedDebloat, Reading, SwitchState, Target, ValueChange,
};
use super::suggestions;
use crate::elevation::{Launch, Task};
use crate::error::{AppError, AppResult};
use crate::journal::{ChangeJournal, JournalChange};

/// Görev kapatmak hızlıdır.
const TASK_TIMEOUT: Duration = Duration::from_secs(2 * 60);
/// Windows özellikleri dakikalar sürebilir, özellikle bir güncellemeyle çakışırsa.
const FEATURE_TIMEOUT: Duration = Duration::from_secs(15 * 60);

struct Prepared {
    entry: &'static Entry,
    /// Kayıt defteri ayarlarında dolu.
    values: Vec<ValueChange>,
}

/// Hiçbir şeyi değiştirmez; onaylanırsa neyin değişeceğini döndürür.
pub fn plan(machine: &impl Machine, ids: &[String]) -> DebloatPlan {
    let (prepared, rejected) = prepare(machine, ids);
    DebloatPlan {
        items: prepared
            .into_iter()
            .map(|item| PlannedDebloat {
                id: item.entry.id,
                name: item.entry.name,
                group: item.entry.target.group(),
                location: item.entry.target.location(),
                reversibility: item.entry.reversibility,
                values: item.values,
            })
            .collect(),
        rejected,
    }
}

/// Seçilen öğeleri kapatır. Bir öğenin başarısızlığı diğerlerini durdurmaz.
pub fn turn_off(
    machine: &impl Machine,
    ids: &[String],
    journal: &ChangeJournal,
) -> AppResult<Vec<DebloatResult>> {
    let (prepared, mut results) = prepare(machine, ids);
    let changes = prepared
        .into_iter()
        .map(|item| Change {
            entry: item.entry,
            state: SwitchState::Off,
            values: item.values,
        })
        .collect();

    results.extend(apply(machine, changes, None, journal)?);
    Ok(results)
}

/// Uygulanacak, denetlenmiş bir değişiklik.
pub struct Change {
    pub entry: &'static Entry,
    /// Değişiklikten sonraki durum.
    pub state: SwitchState,
    pub values: Vec<ValueChange>,
}

/// Önce hepsini kayda yazar, sonra değiştirir. `undo_of` doluysa bu, o kaydın geri
/// alınmasıdır. Tüm değişiklikler aynı yönde (hepsi kapatma ya da hepsi açma) olmalıdır.
pub fn apply(
    machine: &impl Machine,
    changes: Vec<Change>,
    undo_of: Option<usize>,
    journal: &ChangeJournal,
) -> AppResult<Vec<DebloatResult>> {
    let log = Log { journal, undo_of };
    let (admin, user): (Vec<_>, Vec<_>) = log
        .record_all(changes)?
        .into_iter()
        .partition(|recorded| recorded.change.entry.target.group().requires_admin());

    let mut results = apply_suggestions(machine, &user, &log);
    results.extend(apply_elevated(machine, &admin, &log));
    Ok(results)
}

fn apply_suggestions(
    machine: &impl Machine,
    recorded: &[Recorded],
    log: &Log,
) -> Vec<DebloatResult> {
    if recorded.is_empty() {
        return Vec::new();
    }
    let store = match machine.suggestions(true) {
        Ok(store) => store,
        Err(error) => return log.finish_all(recorded, Outcome::Failed, Some(error.to_string())),
    };
    recorded
        .iter()
        .map(
            |item| match suggestions::write(&store, &item.change.values) {
                Ok(()) => log.finish(item, Outcome::Changed, None),
                Err(error) if error.rolled_back => {
                    log.finish(item, Outcome::Failed, Some(error.message))
                }
                Err(error) => log.finish(item, Outcome::Unverified, Some(error.message)),
            },
        )
        .collect()
}

fn apply_elevated(machine: &impl Machine, recorded: &[Recorded], log: &Log) -> Vec<DebloatResult> {
    let Some(state) = recorded.first().map(|item| item.change.state) else {
        return Vec::new();
    };
    let ids = recorded
        .iter()
        .map(|item| item.change.entry.id.to_owned())
        .collect();
    let task = match state {
        SwitchState::Off => Task::TurnOffDebloat(ids),
        SwitchState::On => Task::TurnOnDebloat(ids),
    };

    let has_features = recorded
        .iter()
        .any(|item| item.change.entry.target.group() == DebloatGroup::Features);
    let timeout = if has_features {
        FEATURE_TIMEOUT
    } else {
        TASK_TIMEOUT
    };

    let exit_code = match machine.launch(&task, timeout) {
        Ok(Launch::Declined) => return log.finish_all(recorded, Outcome::Declined, None),
        Ok(Launch::Exited(code)) => Some(code),
        // Kopya hâlâ çalışıyor olabilir; eski durumda görünen öğe için "olmadı" denemez.
        Err(AppError::ElevatedTimeout) => None,
        Err(error) => return log.finish_all(recorded, Outcome::Failed, Some(error.to_string())),
    };

    let entries: Vec<&Entry> = recorded.iter().map(|item| item.change.entry).collect();
    recorded
        .iter()
        .zip(machine.read(&entries))
        .enumerate()
        .map(|(index, (item, reading))| {
            let pending = exit_code.is_some_and(|code| exit_code::needs_restart(code, index));
            let outcome = match reading {
                // Yeniden başlatana kadar Windows eski durumu da gösterebilir.
                _ if pending => Outcome::PendingRestart,
                Reading::Present(now) if now == state => Outcome::Changed,
                Reading::Present(_) if exit_code.is_some() => Outcome::Failed,
                Reading::Present(_) | Reading::Unreadable => Outcome::Unverified,
                Reading::Missing => Outcome::NotFound,
            };
            log.finish(item, outcome, None)
        })
        .collect()
}

/// İstenen kimlikleri katalogla ve güncel durumla eşleştirir.
fn prepare(machine: &impl Machine, ids: &[String]) -> (Vec<Prepared>, Vec<DebloatResult>) {
    let mut rejected = Vec::new();
    let mut seen = HashSet::new();
    let mut entries = Vec::new();
    for id in ids.iter().filter(|id| seen.insert(id.as_str())) {
        match catalog::find(id) {
            Some(entry) => entries.push(entry),
            None => rejected.push(result(id, id, Outcome::NotFound, None)),
        }
    }

    let mut prepared = Vec::new();
    for (entry, reading) in entries.iter().zip(read_all(machine, &entries)) {
        let reject = |outcome| result(entry.id, entry.name, outcome, None);
        match reading {
            Ok((SwitchState::On, values)) => prepared.push(Prepared { entry, values }),
            Ok((SwitchState::Off, _)) => rejected.push(reject(Outcome::AlreadyOff)),
            Err(outcome) => rejected.push(reject(outcome)),
        }
    }
    (prepared, rejected)
}

type Current = Result<(SwitchState, Vec<ValueChange>), Outcome>;

/// Her öğenin durumu; önerilerde kapatmak için yazılacak değerlerle birlikte.
fn read_all(machine: &impl Machine, entries: &[&'static Entry]) -> Vec<Current> {
    let admin: Vec<&Entry> = entries
        .iter()
        .copied()
        .filter(|entry| entry.target.group().requires_admin())
        .collect();
    let mut readings = if admin.is_empty() {
        Vec::new()
    } else {
        machine.read(&admin)
    }
    .into_iter();

    entries
        .iter()
        .map(|entry| match entry.target {
            Target::Suggestions(names) => {
                let values = machine
                    .suggestions(false)
                    .and_then(|store| Ok(suggestions::turn_off_changes(&store, names)?))
                    .map_err(|_| Outcome::Failed)?;
                let state = if values.is_empty() {
                    SwitchState::Off
                } else {
                    SwitchState::On
                };
                Ok((state, values))
            }
            Target::EdgePolicy(_) | Target::Task(_) | Target::Feature(_) => match readings.next() {
                Some(Reading::Present(state)) => Ok((state, turn_off_values(entry.target))),
                Some(Reading::Missing) => Err(Outcome::NotFound),
                Some(Reading::Unreadable) | None => Err(Outcome::Failed),
            },
        })
        .collect()
}

/// Yönetici isteyen öğeyi kapatırken yazılacak kayıt defteri değerleri.
fn turn_off_values(target: Target) -> Vec<ValueChange> {
    match target {
        Target::EdgePolicy(name) => vec![edge::change_to(name, SwitchState::Off)],
        _ => Vec::new(),
    }
}

/// Kayda yazılmış, henüz sonuçlanmamış değişiklik.
struct Recorded {
    /// Kayıt kimliği.
    id: usize,
    change: Change,
}

/// Kayıt yazımı. Geri almada kayıtlar `undoOf` ile asıl değişikliğe bağlanır.
struct Log<'a> {
    journal: &'a ChangeJournal,
    undo_of: Option<usize>,
}

impl Log<'_> {
    /// Biri yazılamazsa öncekiler "gerçekleşmedi" diye işaretlenir ve hata döner.
    fn record_all(&self, changes: Vec<Change>) -> AppResult<Vec<Recorded>> {
        let mut recorded = Vec::with_capacity(changes.len());
        for change in changes {
            let record = JournalChange::DebloatChanged(DebloatChangeRecord {
                id: change.entry.id.to_owned(),
                name: change.entry.name.to_owned(),
                group: change.entry.target.group(),
                state: change.state,
                values: change.values.clone(),
            });
            let written = match self.undo_of {
                Some(original) => self.journal.record_undo(original, record),
                None => self.journal.record(record),
            };
            match written {
                Ok(id) => recorded.push(Recorded { id, change }),
                Err(error) => {
                    self.finish_all(&recorded, Outcome::Failed, Some(error.to_string()));
                    return Err(error);
                }
            }
        }
        Ok(recorded)
    }

    fn finish_all(
        &self,
        recorded: &[Recorded],
        outcome: Outcome,
        message: Option<String>,
    ) -> Vec<DebloatResult> {
        recorded
            .iter()
            .map(|item| self.finish(item, outcome, message.clone()))
            .collect()
    }

    /// Sonucu döndürür; değişiklik gerçekleşmediyse bunu kayda da yazar. O yazma başarısız
    /// olsa bile sonuç kullanıcıya gider.
    fn finish(&self, item: &Recorded, outcome: Outcome, message: Option<String>) -> DebloatResult {
        let entry = item.change.entry;
        // "Doğrulanamadı": değişiklik olmuş olabilir, kayıt geri alınabilir kalsın. Geri
        // almada ise tersi: deneme "olmadı" sayılır ki asıl kayıt yeniden denenebilsin.
        let keep = match outcome {
            Outcome::Changed | Outcome::PendingRestart => true,
            Outcome::Unverified => self.undo_of.is_none(),
            _ => false,
        };
        if !keep {
            let failed = JournalChange::DebloatChangeFailed(DebloatChangeFailedRecord {
                change_id: item.id,
                id: entry.id.to_owned(),
                name: entry.name.to_owned(),
                outcome,
                message: message.clone(),
            });
            // Başarısız geri alma kendi denemesine bağlanır: deneme iptal sayılır.
            let _ = match self.undo_of {
                Some(_) => self.journal.record_undo(item.id, failed),
                None => self.journal.record(failed),
            };
        }
        result(entry.id, entry.name, outcome, message)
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
    use super::super::machine::ThisMachine;
    use super::super::machine::testing::{FakeLaunch, FakeMachine};
    use super::super::suggestions::ValueStore;
    use super::*;
    use crate::journal::testing::TempJournal;
    use SwitchState::{Off, On};

    const TIPS: &str = "SubscribedContent-338389Enabled";
    const START: &str = "SubscribedContent-338388Enabled";
    const PANE: &str = "SystemPaneSuggestionsEnabled";

    fn ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| (*id).to_owned()).collect()
    }

    /// Kayıtların kısa özeti: değişiklik "ad", gerçekleşmeyen "!ad@kimlik".
    fn summary(journal: &ChangeJournal) -> Vec<String> {
        journal
            .read_all()
            .unwrap()
            .into_iter()
            .map(|stored| match stored.entry.unwrap().change {
                JournalChange::DebloatChanged(record) => record.id,
                JournalChange::DebloatChangeFailed(record) => {
                    format!("!{}@{}", record.id, record.change_id)
                }
                other => panic!("beklenmeyen kayıt: {other:?}"),
            })
            .collect()
    }

    fn outcomes(results: &[DebloatResult]) -> Vec<(&str, Outcome)> {
        results
            .iter()
            .map(|result| (result.id.as_str(), result.outcome))
            .collect()
    }

    fn two_tasks() -> FakeMachine {
        FakeMachine::new(&[], &[("ceip-consolidator", On), ("autochk-proxy", On)])
    }

    #[test]
    fn plan_changes_nothing_and_explains_rejections() {
        let machine = FakeMachine::new(
            &[(TIPS, 0), (PANE, 1)],
            &[
                ("ceip-consolidator", On),
                ("disk-diagnostic-collector", Off),
            ],
        );
        let plan = plan(
            &machine,
            &ids(&[
                "start-suggestions",
                "start-suggestions",
                "ceip-consolidator",
                "windows-tips",
                "disk-diagnostic-collector",
                "autochk-proxy",
                "yok",
            ]),
        );
        let items: Vec<_> = plan
            .items
            .iter()
            .map(|item| (item.id, item.values.len()))
            .collect();
        assert_eq!(items, [("start-suggestions", 2), ("ceip-consolidator", 0)]);
        assert_eq!(
            outcomes(&plan.rejected),
            [
                ("yok", Outcome::NotFound),
                ("windows-tips", Outcome::AlreadyOff),
                ("disk-diagnostic-collector", Outcome::AlreadyOff),
                ("autochk-proxy", Outcome::NotFound),
            ]
        );
        assert_eq!(machine.store.get(PANE).unwrap(), Some(1));
        assert!(machine.launched.borrow().is_empty());
    }

    #[test]
    fn suggestions_are_turned_off_without_admin_and_keep_previous_values() {
        let (_dir, journal) = TempJournal::new("debloat-off");
        let machine = FakeMachine::new(&[(PANE, 1)], &[]);
        let results = turn_off(&machine, &ids(&["start-suggestions"]), &journal).unwrap();

        assert_eq!(
            outcomes(&results),
            [("start-suggestions", Outcome::Changed)]
        );
        assert!(machine.launched.borrow().is_empty());
        assert_eq!(machine.store.get(START).unwrap(), Some(0));
        let entries = journal.read_all().unwrap();
        let JournalChange::DebloatChanged(record) = &entries[0].entry.as_ref().unwrap().change
        else {
            panic!("değişiklik kaydı olmalı");
        };
        let before: Vec<_> = record
            .values
            .iter()
            .map(|value| (value.name.as_str(), value.before))
            .collect();
        assert_eq!(before, [(START, None), (PANE, Some(1))]);
    }

    #[test]
    fn tasks_share_one_elevated_launch() {
        let (_dir, journal) = TempJournal::new("debloat-tasks");
        let machine = two_tasks();
        machine.store.set(TIPS, Some(1)).unwrap();
        let results = turn_off(
            &machine,
            &ids(&["ceip-consolidator", "windows-tips", "autochk-proxy"]),
            &journal,
        )
        .unwrap();

        assert!(results.iter().all(|item| item.outcome == Outcome::Changed));
        assert_eq!(
            *machine.launched.borrow(),
            [Task::TurnOffDebloat(ids(&[
                "ceip-consolidator",
                "autochk-proxy"
            ]))]
        );
        assert_eq!(
            summary(&journal),
            ["ceip-consolidator", "windows-tips", "autochk-proxy"]
        );
    }

    #[test]
    fn edge_policies_show_their_value_and_need_admin() {
        let (_dir, journal) = TempJournal::new("debloat-edge");
        let machine = FakeMachine::new(&[], &[("edge-startup-boost", On)]);
        let request = ids(&["edge-startup-boost"]);

        let plan = plan(&machine, &request);
        assert_eq!(
            plan.items[0].values,
            [edge::change_to("StartupBoostEnabled", Off)]
        );
        assert!(machine.launched.borrow().is_empty());

        let results = turn_off(&machine, &request, &journal).unwrap();
        assert_eq!(
            outcomes(&results),
            [("edge-startup-boost", Outcome::Changed)]
        );
        assert_eq!(
            *machine.launched.borrow(),
            [Task::TurnOffDebloat(request.clone())]
        );
        assert_eq!(summary(&journal), ["edge-startup-boost"]);
    }

    #[test]
    fn outcomes_come_from_rereading() {
        // Davranış, beklenen sonuç, kayda "gerçekleşmedi" yazılır mı?
        for (name, launch, outcome, failed) in [
            ("declined", FakeLaunch::Declined, Outcome::Declined, true),
            ("nothing", FakeLaunch::DoesNothing, Outcome::Failed, true),
            ("start", FakeLaunch::CannotStart, Outcome::Failed, true),
            (
                "restart",
                FakeLaunch::NeedsRestart,
                Outcome::PendingRestart,
                false,
            ),
            ("timeout", FakeLaunch::TimesOut, Outcome::Unverified, false),
        ] {
            let (_dir, journal) = TempJournal::new(&format!("debloat-launch-{name}"));
            let machine = two_tasks().launching(launch);
            let results = turn_off(&machine, &ids(&["autochk-proxy"]), &journal).unwrap();
            assert_eq!(outcomes(&results), [("autochk-proxy", outcome)], "{name}");
            let expected: &[&str] = if failed {
                &["autochk-proxy", "!autochk-proxy@0"]
            } else {
                &["autochk-proxy"]
            };
            assert_eq!(summary(&journal), expected, "{name}");
        }
    }

    #[test]
    fn declining_admin_does_not_cancel_the_suggestions() {
        let (_dir, journal) = TempJournal::new("debloat-mixed");
        let machine = two_tasks().launching(FakeLaunch::Declined);
        let results =
            turn_off(&machine, &ids(&["autochk-proxy", "windows-tips"]), &journal).unwrap();
        assert_eq!(
            outcomes(&results),
            [
                ("windows-tips", Outcome::Changed),
                ("autochk-proxy", Outcome::Declined),
            ]
        );
    }

    #[test]
    fn a_refused_write_is_recorded_and_does_not_stop_the_others() {
        let (_dir, journal) = TempJournal::new("debloat-failed");
        let machine = FakeMachine::new(&[(START, 0), (PANE, 1), (TIPS, 1)], &[]);
        machine.store.fails_on.borrow_mut().push(PANE);
        let results = turn_off(
            &machine,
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
        assert_eq!(
            summary(&journal),
            ["start-suggestions", "windows-tips", "!start-suggestions@0"]
        );
    }

    #[test]
    fn a_half_finished_change_stays_undoable() {
        let (_dir, journal) = TempJournal::new("debloat-half");
        let machine = FakeMachine::new(&[(START, 1), (PANE, 1)], &[]);
        // START yazılır ama geri döndürülemez; PANE hiç yazılamaz.
        machine.store.locks_after_write.set(Some(START));
        machine.store.fails_on.borrow_mut().push(PANE);
        let results = turn_off(&machine, &ids(&["start-suggestions"]), &journal).unwrap();

        assert_eq!(results[0].outcome, Outcome::Unverified);
        assert_eq!(machine.store.get(START).unwrap(), Some(0));
        assert_eq!(summary(&journal), ["start-suggestions"]);
    }

    #[test]
    fn nothing_changes_when_the_journal_cannot_be_written() {
        let (dir, journal) = TempJournal::new("debloat-unwritable");
        std::fs::create_dir_all(dir.file()).unwrap();
        let machine = two_tasks();
        machine.store.set(TIPS, Some(1)).unwrap();
        let request = ids(&["windows-tips", "autochk-proxy"]);
        assert!(turn_off(&machine, &request, &journal).is_err());
        assert_eq!(machine.store.get(TIPS).unwrap(), Some(1));
        assert!(machine.launched.borrow().is_empty());
    }

    /// Gerçek durumu SADECE OKUR: kuru çalıştırma planını yazdırır, hiçbir şeyi değiştirmez.
    /// Elle çalıştırılır: `cargo test plans_debloat_on_this_machine -- --ignored --nocapture`
    #[test]
    #[ignore = "gerçek sistem verisi okur"]
    fn plans_debloat_on_this_machine() {
        let all: Vec<String> = catalog::entries()
            .map(|entry| entry.id.to_owned())
            .collect();
        let plan = plan(&ThisMachine, &all);
        for item in &plan.items {
            println!(
                "{} | {} | {} değer",
                item.id,
                item.location,
                item.values.len()
            );
        }
        println!("reddedilen: {:?}", outcomes(&plan.rejected));
    }
}
